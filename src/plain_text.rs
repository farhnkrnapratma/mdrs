use std::sync::OnceLock;

use regex::{Captures, Regex};

use crate::define::is_js_space;

const ENTITIES: [(&str, &str, bool); 23] = [
    ("&#x2F;", "/", true),
    ("&#47;", "/", false),
    ("&#x27;", "'", true),
    ("&#39;", "'", false),
    ("&apos;", "'", true),
    ("&quot;", "\"", true),
    ("&#34;", "\"", false),
    ("&#x22;", "\"", true),
    ("&lt;", "<", true),
    ("&#60;", "<", false),
    ("&#x3C;", "<", true),
    ("&gt;", ">", true),
    ("&#62;", ">", false),
    ("&#x3E;", ">", true),
    ("&nbsp;", " ", true),
    ("&#160;", " ", false),
    ("&ndash;", "-", true),
    ("&#8211;", "-", false),
    ("&mdash;", "-", true),
    ("&#8212;", "-", false),
    ("&amp;", "&", true),
    ("&#38;", "&", false),
    ("&#x26;", "&", true),
];

fn replace_entity(text: &str, entity: &str, with: &str, ignore_case: bool) -> String {
    let mut output = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        output.push_str(&rest[..at]);
        let candidate = &rest[at..];
        let found = candidate.get(..entity.len()).is_some_and(|head| {
            if ignore_case {
                head.eq_ignore_ascii_case(entity)
            } else {
                head == entity
            }
        });
        if found {
            output.push_str(with);
            rest = &candidate[entity.len()..];
        } else {
            output.push('&');
            rest = &candidate[1..];
        }
    }
    output.push_str(rest);
    output
}

/// Decodes the handful of HTML entities that page text and titles use; other entities stay as
/// they are.
#[must_use]
pub fn decode_html_entities(text: &str) -> String {
    ENTITIES
        .iter()
        .fold(text.to_owned(), |text, (entity, with, ignore_case)| {
            if text.contains('&') {
                replace_entity(&text, entity, with, *ignore_case)
            } else {
                text
            }
        })
}

#[expect(
    clippy::expect_used,
    reason = "constant patterns; the plain text tests compile each one"
)]
fn pattern(cell: &'static OnceLock<Regex>, source: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(source).expect("plain text pattern"))
}

macro_rules! re {
    ($source:expr) => {{
        static CELL: OnceLock<Regex> = OnceLock::new();
        pattern(&CELL, $source)
    }};
}

struct FenceScan<'a> {
    text: &'a str,
    line_end: usize,
    longest: Option<(usize, u8, usize)>,
}

impl FenceScan<'_> {
    fn line_end(&mut self, from: usize) -> Option<usize> {
        if self.line_end < from {
            self.line_end = self.text[from..]
                .find('\n')
                .map_or(usize::MAX, |offset| from + offset);
        }
        (self.line_end != usize::MAX).then_some(self.line_end)
    }

    fn longest(&mut self, body_start: usize, marker: u8) -> usize {
        if let Some((start, seen, most)) = self.longest
            && start == body_start
            && seen == marker
        {
            return most;
        }
        let most = self.text.as_bytes()[body_start..]
            .split(|&byte| byte != marker)
            .map(<[u8]>::len)
            .max()
            .unwrap_or(0);
        self.longest = Some((body_start, marker, most));
        most
    }

    fn fence(&mut self, at: usize, run: usize) -> Option<(usize, std::ops::Range<usize>)> {
        let body_start = self.line_end(at + run)? + 1;
        let body = &self.text[body_start..];
        let marker = self.text.as_bytes()[at];
        let skip_full = self
            .longest
            .is_some_and(|(start, seen, most)| start == body_start && seen == marker && most < run);
        let length = if !skip_full && body.contains(&self.text[at..at + run]) {
            run
        } else {
            run.min(self.longest(body_start, marker))
        };
        if length < 3 {
            return None;
        }
        let close = body.find(&self.text[at..at + length])?;
        Some((body_start + close + length, body_start..body_start + close))
    }
}

fn keep_fences(text: &str, keep: &mut impl FnMut(&str) -> String) -> String {
    let mut output = String::with_capacity(text.len());
    let mut scan = FenceScan {
        text,
        line_end: 0,
        longest: None,
    };
    let bytes = text.as_bytes();
    let mut cursor = 0;
    let mut at = 0;
    while at < text.len() {
        let marker = bytes[at];
        if marker != b'`' && marker != b'~' {
            at += text[at..].chars().next().map_or(1, char::len_utf8);
            continue;
        }
        let run = bytes[at..]
            .iter()
            .take_while(|&&byte| byte == marker)
            .count();
        if run >= 3
            && let Some((end, body)) = scan.fence(at, run)
        {
            output.push_str(&text[cursor..at]);
            output.push_str(&keep(&text[body]));
            cursor = end;
            at = end;
        } else {
            at += run;
        }
    }
    output.push_str(&text[cursor..]);
    output
}

const EOL: &str = r"(\r\n|[\n\r\x{2028}\x{2029}]|\z)";

const STEPS: [(&str, &str); 14] = [
    (r"`([^`]+)`", "${1}"),
    (r"!\[([^\]]*)\]\([^)]+\)", "${1}"),
    (r"\[([^\]]+)\]\([^)]+\)", "${1}"),
    (r"\[([^\]]+)\]\[[^\]]*\]", "${1}"),
    (
        r#"(?mR)^[ \t]*:{2,3}(?:callout|details|tab)(?-u:\b)[^\n]*?(?-u:\b)(?:title|summary|label)="(?P<v1>[^"]*)"[^\n]*$"#,
        "${v1}",
    ),
    (
        r"(?mR)^[ \t]*:{2,}(?:[a-zA-Z][a-zA-Z-]*(?:[ \t][^\n]*)?)?[ \t]*$",
        "",
    ),
    (
        r"(?mR)^#{1,6}[\s\x{FEFF}]+(?P<v1>[^\n\r\x{2028}\x{2029}]+)$",
        "${v1}",
    ),
    (
        r"(?mR)^>[\s\x{FEFF}]?(?P<v1>[^\n\r\x{2028}\x{2029}]*)$",
        "${v1}",
    ),
    (r"(?mR)^[-*_]{3,}[\s\x{FEFF}]*$", ""),
    (
        r"(?mR)^(?P<v1>[\s\x{FEFF}]*)(?:[*+-]|[0-9]+\.)[\s\x{FEFF}]+(?P<v2>[^\n\r\x{2028}\x{2029}]+)$",
        "${v1}${v2}",
    ),
    (
        r"\*\*([^\n\r\x{2028}\x{2029}]*?)\*\*|__([^\n\r\x{2028}\x{2029}]*?)__",
        "${1}${2}",
    ),
    (
        r"\*([^\n\r\x{2028}\x{2029}]*?)\*|_([^\n\r\x{2028}\x{2029}]*?)_",
        "${1}${2}",
    ),
    (r"~~([^\n\r\x{2028}\x{2029}]*?)~~", "${1}"),
    (r"<[^>]*>", ""),
];

/// JavaScript's multiline `$` also matches between `\r` and `\n`; the regex crate's cannot,
/// so a trailing `$` becomes a captured line break that the replacement puts back.
fn js_pattern(source: &str) -> String {
    source.strip_suffix('$').map_or_else(
        || source.to_owned(),
        |head| format!("{head}(?P<eol>{})", &EOL[1..EOL.len() - 1]),
    )
}

/// Turns an MDRS document into plain text for feeds, search and text exports.
#[must_use]
pub fn markdown_to_plain_text(markdown: &str) -> String {
    if markdown.is_empty() {
        return String::new();
    }
    let source = crate::placeholders::strip_placeholder_chars(markdown);
    let mut kept: Vec<String> = Vec::new();
    let mut keep = |value: &str| {
        kept.push(value.to_owned());
        format!("\u{E000}{}\u{E001}", kept.len() - 1)
    };
    let text = crate::extract_frontmatter(&source).body.to_owned();
    let text = re!(r"<!--(?s:.)*?-->").replace_all(&text, "").into_owned();
    let text = keep_fences(&text, &mut keep);
    let text = re!(
        r"(?imR)^[ \t]*:::math[ \t]*\n((?s:.)*?)\n[ \t]*:::[ \t]*(\r\n|[\n\r\x{2028}\x{2029}]|\z)"
    )
    .replace_all(&text, |found: &Captures| {
        format!("{}{}", keep(&found[1]), &found[2])
    })
    .into_owned();
    let text = re!(r"\$\$([^\n]+?)\$\$")
        .replace_all(&text, |found: &Captures| {
            keep(found[1].trim_matches(is_js_space))
        })
        .into_owned();
    static CELLS: [OnceLock<Regex>; STEPS.len()] = [const { OnceLock::new() }; STEPS.len()];
    let text = STEPS
        .iter()
        .zip(&CELLS)
        .fold(text, |text, ((source, with), cell)| {
            #[expect(
                clippy::expect_used,
                reason = "constant patterns; the plain text tests run each step"
            )]
            let regex =
                cell.get_or_init(|| Regex::new(&js_pattern(source)).expect("plain text pattern"));
            if source.ends_with('$') {
                regex
                    .replace_all(&text, format!("{with}${{eol}}").as_str())
                    .into_owned()
            } else {
                regex.replace_all(&text, *with).into_owned()
            }
        });
    let text = decode_html_entities(&text);
    let text = re!(r"\x{E000}([0-9]+)\x{E001}")
        .replace_all(&text, |found: &Captures| {
            found[1]
                .parse::<usize>()
                .ok()
                .and_then(|index| kept.get(index))
                .map_or("undefined", String::as_str)
                .to_owned()
        })
        .into_owned();
    let text = re!(r"\n{3,}").replace_all(&text, "\n\n");
    text.trim_matches(is_js_space).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_markdown_is_empty_text() {
        assert_eq!(markdown_to_plain_text(""), "");
    }

    #[test]
    fn keeps_fences_like_the_longest_first_search() {
        let kept = |text: &str| {
            let mut bodies = Vec::new();
            let out = keep_fences(text, &mut |body: &str| {
                bodies.push(body.to_owned());
                "[kept]".to_owned()
            });
            (out, bodies)
        };
        assert_eq!(
            kept("a ```x\nb\n``` c"),
            ("a [kept] c".to_owned(), vec!["b\n".to_owned()])
        );
        assert_eq!(
            kept("`````\nb\n```` c"),
            ("[kept] c".to_owned(), vec!["b\n".to_owned()])
        );
        assert_eq!(
            kept("``` ````\nb\n``\n```"),
            ("[kept]".to_owned(), vec!["b\n``\n".to_owned()])
        );
        assert_eq!(
            kept("~~~\nb\n```"),
            ("~~~\nb\n```".to_owned(), Vec::<String>::new())
        );
        assert_eq!(
            kept("``\nb\n``"),
            ("``\nb\n``".to_owned(), Vec::<String>::new())
        );
        assert_eq!(
            kept("```no newline"),
            ("```no newline".to_owned(), Vec::<String>::new())
        );
        assert_eq!(
            kept("é```\n😀\n```"),
            ("é[kept]".to_owned(), vec!["😀\n".to_owned()])
        );
    }

    #[test]
    fn plain_text_of_long_marker_runs_is_fast() {
        let run = "`".repeat(50_000);
        let openers = "``` ".repeat(12_500);
        let start = std::time::Instant::now();
        for text in [
            run.clone(),
            format!("{run}\nx"),
            format!("{openers}\n{}", "x".repeat(50_000)),
            format!("{openers}{}", "~".repeat(50_000)),
        ] {
            assert!(!markdown_to_plain_text(&text).is_empty());
        }
        let elapsed = start.elapsed();
        assert!(elapsed < std::time::Duration::from_secs(5), "{elapsed:?}");
    }
}
