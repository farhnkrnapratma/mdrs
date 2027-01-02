use std::fmt::Write as _;
use std::sync::OnceLock;

use regex::{Captures, Regex};
use rustc_hash::FxHashSet;

use crate::HeadingItem;
use crate::define::is_js_space;
use crate::plain_text::decode_html_entities;
use crate::sanitize::decode_entities;

#[expect(
    clippy::expect_used,
    reason = "constant patterns; the heading tests compile each one"
)]
fn re(cell: &'static OnceLock<Regex>, source: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(source).expect("heading pattern"))
}

macro_rules! re {
    ($source:expr) => {{
        static CELL: OnceLock<Regex> = OnceLock::new();
        re(&CELL, $source)
    }};
}

fn find_ci(text: &str, needle: &str) -> Option<usize> {
    text.as_bytes()
        .windows(needle.len())
        .position(|window| window.eq_ignore_ascii_case(needle.as_bytes()))
}

fn is_line_break(ch: char) -> bool {
    matches!(ch, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

pub(crate) fn replace_katex_with_source(html: &str) -> String {
    const OPENING: &str = "<span class=\"katex\">";
    let span_tag = re!(r"<(/?)span(?-u:\b)[^>]*>");
    let annotation = re!(r"<annotation[^>]*>((?s:.)*?)</annotation>");
    let mut output = String::with_capacity(html.len());
    let mut position = 0;
    while let Some(relative) = html[position..].find(OPENING) {
        let start = position + relative;
        output.push_str(&html[position..start]);
        let mut depth = 0i32;
        let end = span_tag.captures_iter(&html[start..]).find_map(|tag| {
            depth += if tag[1].is_empty() { 1 } else { -1 };
            (depth == 0).then(|| start + tag.get(0).map_or(0, |whole| whole.end()))
        });
        let Some(end) = end else {
            output.push_str(&html[start..]);
            return output;
        };
        if let Some(source) = annotation.captures(&html[start..end]) {
            output.push_str(&source[1]);
        }
        position = end;
    }
    output.push_str(&html[position..]);
    output
}

fn slug(content: &str) -> String {
    let source = replace_katex_with_source(content);
    let text = re!(r"<[^>]*>").replace_all(&source, "");
    let lower = decode_entities(&text).to_lowercase();
    let slug = re!(r"[^\p{L}\p{M}\p{Nd}\p{Nl}\p{Pc} -]")
        .replace_all(&lower, "")
        .replace(' ', "-");
    // Dropping ASCII bytes keeps UTF-8 valid, so this never replaces anything.
    String::from_utf8_lossy(&crate::kernel::slug::id_bytes(slug.as_bytes())).into_owned()
}

struct Heading<'a> {
    level: u8,
    attrs: &'a str,
    content: &'a str,
    start: usize,
    end: usize,
}

fn next_heading(html: &str, from: usize) -> Option<Heading<'_>> {
    let opening = re!(r"(?i)<h([1-6])([^>]*)>");
    let mut search = from;
    while let Some(found) = opening.captures_at(html, search) {
        let Some(whole) = found.get(0) else { break };
        let level = found[1].as_bytes()[0];
        let rest = &html[whole.end()..];
        let line = rest.find(is_line_break).map_or(rest, |at| &rest[..at]);
        if let Some(close) = find_ci(line, &format!("</h{}>", level as char)) {
            return Some(Heading {
                level: level - b'0',
                attrs: found.get(2).map_or("", |attrs| attrs.as_str()),
                content: &rest[..close],
                start: whole.start(),
                end: whole.end() + close + 5,
            });
        }
        search = whole.start() + 1;
    }
    None
}

pub(crate) fn inject_heading_ids(html: &str) -> String {
    let mut output = String::with_capacity(html.len());
    let mut used_ids = FxHashSet::default();
    let mut fallback = 0;
    let mut cursor = 0;
    while let Some(heading) = next_heading(html, cursor) {
        output.push_str(&html[cursor..heading.start]);
        cursor = heading.end;
        if heading.attrs.contains("id=") {
            if let Some(id) = re!(r#"id="([^"]*)""#).captures(heading.attrs) {
                used_ids.insert(id[1].to_owned());
            }
            output.push_str(&html[heading.start..heading.end]);
            continue;
        }
        let slug = slug(heading.content);
        let base = if slug.is_empty() {
            fallback += 1;
            format!("mdrs-heading-{}", fallback - 1)
        } else {
            format!("mdrs-{slug}")
        };
        let mut id = base.clone();
        let mut counter = 1;
        while used_ids.contains(&id) {
            id = format!("{base}-{counter}");
            counter += 1;
        }
        let level = heading.level;
        let _ = write!(
            output,
            "<h{level}{} id=\"{id}\">{}</h{level}>",
            heading.attrs, heading.content
        );
        used_ids.insert(id);
    }
    output.push_str(&html[cursor..]);
    output
}

const KEPT_TAGS: [&str; 6] = ["code", "kbd", "em", "strong", "sub", "sup"];

fn keeps_tag(after: &str) -> bool {
    KEPT_TAGS.iter().any(|name| {
        let starts = |text: &str| {
            text.get(..name.len())
                .is_some_and(|head| head.eq_ignore_ascii_case(name))
        };
        if let Some(closing) = after.strip_prefix('/') {
            return starts(closing);
        }
        starts(after)
            && !after[name.len()..]
                .bytes()
                .next()
                .is_some_and(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    })
}

fn strip_unkept_tags(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut cursor = 0;
    let mut search = 0;
    while let Some(relative) = text[search..].find('<') {
        let at = search + relative;
        let after = &text[at + 1..];
        let close = after.find('>').filter(|&end| end > 0);
        match close {
            Some(end) if !keeps_tag(after) => {
                output.push_str(&text[cursor..at]);
                cursor = at + 1 + end + 1;
                search = cursor;
            }
            _ => search = at + 1,
        }
    }
    output.push_str(&text[cursor..]);
    output
}

pub(crate) fn extract_headings(html: &str) -> Vec<HeadingItem> {
    let opening = re!(r#"(?i)<h([2-6])(?-u:\b)[^>]*(?-u:\b)id="([^"]*)"[^>]*>"#);
    let hidden = re!(
        r#"(?i)class="[^"]*(?-u:\b)mdrs-sr-only(?-u:\b)|[\s\x{FEFF}]hidden(?:[\s\x{FEFF}]|>|=)|aria-hidden="true""#
    );
    let anchor = re!(r#"(?i)<a(?-u:\b)[^>]*class="[^"]*mdrs-anchor[^"]*"[^>]*>(?s:.)*?</a>"#);
    let mut headings = Vec::new();
    let mut search = 0;
    while let Some(found) = opening.captures_at(html, search) {
        let Some(whole) = found.get(0) else { break };
        let rest = &html[whole.end()..];
        let Some(close) = find_ci(rest, &format!("</h{}>", &found[1])) else {
            search = whole.start() + 1;
            continue;
        };
        search = whole.end() + close + 5;
        let tag = whole.as_str();
        let opening_tag = tag.find('>').map_or(tag, |end| &tag[..=end]);
        if hidden.is_match(opening_tag) {
            continue;
        }
        let content = replace_katex_with_source(&rest[..close]);
        let content = anchor.replace_all(&content, "");
        let content = strip_unkept_tags(content.trim_matches(is_js_space));
        headings.push(HeadingItem {
            id: found[2].to_owned(),
            text: decode_html_entities(&content),
            level: found[1].as_bytes()[0] - b'0',
        });
    }
    headings
}

pub(crate) fn prefix_hash_links(html: &str) -> String {
    let ids: FxHashSet<&str> = re!(r#"[\s\x{FEFF}]id="([^"]+)""#)
        .captures_iter(html)
        .filter_map(|found| found.get(1).map(|id| id.as_str()))
        .collect();
    re!(r#"(?i)(<a(?-u:\b)[^>]*[\s\x{FEFF}]href=")#([^"]+)""#)
        .replace_all(html, |found: &Captures| {
            let target = &found[2];
            let prefixed = format!("mdrs-{target}");
            if ids.contains(target)
                || target.starts_with("mdrs-")
                || !ids.contains(prefixed.as_str())
            {
                found[0].to_owned()
            } else {
                format!("{}#{prefixed}\"", &found[1])
            }
        })
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn injects_unique_ids() {
        assert_eq!(
            inject_heading_ids(
                "<h2>A b</h2><H2>A b</H2><h3 data-id=\"x\">K</h3><h2>!</h2><h2>a\nb</h2><h1 id=\"mdrs-a-b-1\">i</h1>"
            ),
            "<h2 id=\"mdrs-a-b\">A b</h2><h2 id=\"mdrs-a-b-1\">A b</h2><h3 data-id=\"x\">K</h3><h2 id=\"mdrs-heading-0\">!</h2><h2>a\nb</h2><h1 id=\"mdrs-a-b-1\">i</h1>"
        );
        assert_eq!(inject_heading_ids("<h2>open"), "<h2>open");
    }

    #[test]
    fn writes_ids_of_id_bytes_only() {
        let html = inject_heading_ids(
            "<h2>A \"b\" &amp; c</h2><h2>A \"b\" &amp; c</h2><h2>!</h2><h2>Ⅻ x² snake_case</h2><h2>Café</h2>",
        );
        let ids: Vec<_> = re!(r#"id="([^"]*)""#)
            .captures_iter(&html)
            .map(|id| id[1].to_owned())
            .collect();
        assert_eq!(
            ids,
            [
                "mdrs-a-b--c",
                "mdrs-a-b--c-1",
                "mdrs-heading-0",
                "mdrs-ⅻ-x-snake_case",
                "mdrs-café"
            ]
        );
        for id in ids {
            assert!(id.bytes().all(crate::kernel::slug::is_id_byte), "{id:?}");
        }
    }

    #[test]
    fn slugs_like_github() {
        for (content, expected) in [
            ("Raw <code>&lt;details&gt;</code>", "raw-details"),
            ("<code>filename=&quot;…&quot;</code>", "filename"),
            ("Don&#39;t", "dont"),
            ("Expressions <code>${…}</code>", "expressions-"),
            ("Café Über", "café-über"),
            ("日本語 見出し", "日本語-見出し"),
            ("Ⅻ x² snake_case", "ⅻ-x-snake_case"),
            ("A - B", "a---b"),
            ("😄 Smile", "-smile"),
            ("a\u{a0}b\tc", "abc"),
        ] {
            assert_eq!(slug(content), expected, "{content}");
        }
    }

    #[test]
    fn extracts_visible_headings() {
        let html = "<h2 id=\"a\">A <code>c</code> <b>b</b> &amp;<a class=\"mdrs-anchor\" href=\"#a\">#</a></h2>\
            <h2 class=\"mdrs-sr-only\" id=\"s\">S</h2><h3 hidden id=\"h\">H</h3><h4 aria-hidden=\"true\" id=\"r\">R</h4>\
            <h1 id=\"one\">One</h1><h5 id=\"x\">open";
        let headings = extract_headings(html);
        assert_eq!(headings.len(), 1);
        assert_eq!(headings[0].text, "A <code>c</code> b &");
        assert_eq!(headings[0].level, 2);
        assert_eq!(
            strip_unkept_tags("<em>a</em><embed><> <x"),
            "<em>a</em><> <x"
        );
    }

    #[test]
    fn prefixes_hash_links_and_reads_katex_source() {
        assert_eq!(
            prefix_hash_links(
                "<h2 id=\"mdrs-a\"></h2><a href=\"#a\">a</a><a href=\"#b\">b</a><a href=\"#mdrs-a\">c</a>"
            ),
            "<h2 id=\"mdrs-a\"></h2><a href=\"#mdrs-a\">a</a><a href=\"#b\">b</a><a href=\"#mdrs-a\">c</a>"
        );
        assert_eq!(
            replace_katex_with_source(
                "a<span class=\"katex\"><span><annotation encoding=\"x\">x^2</annotation></span></span>b<span class=\"katex\"><span></span></span><span class=\"katex\">"
            ),
            "ax^2b<span class=\"katex\">"
        );
    }

    #[test]
    fn keeps_headings_with_an_unquoted_id() {
        assert_eq!(inject_heading_ids("<h2 id=x>A</h2>"), "<h2 id=x>A</h2>");
    }
}
