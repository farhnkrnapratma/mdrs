use katex::{KatexContext, Settings};

use crate::RenderError;
use crate::placeholders::{CLOSE, OPEN, Store, protect_fenced_code, protect_inline_code};
use crate::sanitize::escape_html;

pub(crate) struct MathSource {
    key: String,
    pub(crate) source: String,
    display: bool,
}

fn quote_marker(line: &str) -> Option<usize> {
    let spaces = line
        .bytes()
        .take(4)
        .take_while(|byte| *byte == b' ')
        .count();
    if spaces > 3 || line.as_bytes().get(spaces) != Some(&b'>') {
        return None;
    }
    let after = spaces + 1;
    Some(after + usize::from(line.as_bytes().get(after) == Some(&b' ')))
}

fn block_prefix(line: &str) -> (&str, &str) {
    let mut rest = line;
    while let Some(used) = quote_marker(rest) {
        rest = &rest[used..];
    }
    let spaces = rest
        .bytes()
        .take(4)
        .take_while(|byte| *byte == b' ')
        .count();
    let indent = if spaces > 3 { 0 } else { spaces };
    let split = line.len() - rest.len() + indent;
    (&line[..split], &line[split..])
}

fn math_open(line: &str) -> Option<&str> {
    let (prefix, rest) = block_prefix(line);
    let tail = rest
        .get(..7)
        .filter(|head| head.eq_ignore_ascii_case(":::math"))?;
    rest[tail.len()..]
        .trim_matches([' ', '\t'])
        .is_empty()
        .then_some(prefix)
}

fn math_close(line: &str) -> bool {
    let (_, rest) = block_prefix(line);
    rest.strip_prefix(":::")
        .is_some_and(|tail| tail.trim_matches([' ', '\t']).is_empty())
}

fn decode_entities(value: &str) -> String {
    value
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
}

fn not_double_dollar(text: &str, at: usize) -> bool {
    !text[at..].starts_with("$$")
}

fn closes(text: &str, at: usize) -> Option<usize> {
    text[at..].starts_with("$$").then_some(())?;
    let end = at + 2;
    (!text[end..].starts_with(|ch: char| ch.is_ascii_digit())).then_some(end)
}

fn spaced_match(text: &str, start: usize) -> Option<(usize, usize, usize)> {
    let content = start + text[start..].find(|ch| ch != ' ' && ch != '\t')?;
    if content == start {
        return None;
    }
    for (offset, ch) in text[content..].char_indices() {
        let at = content + offset;
        if ch == '\n' {
            return None;
        }
        if !ch.is_whitespace() && ch != '$' {
            let after = at + ch.len_utf8();
            let gap = text[after..]
                .find(|ch| ch != ' ' && ch != '\t')
                .map_or(text.len(), |found| after + found);
            if gap > after
                && let Some(end) = closes(text, gap)
            {
                return Some((content, after, end));
            }
        }
        if !not_double_dollar(text, at) {
            return None;
        }
    }
    None
}

fn tight_match(text: &str, start: usize) -> Option<(usize, usize, usize)> {
    let first = text[start..].chars().next()?;
    if first.is_whitespace() || first == '$' {
        return None;
    }
    let body = start + first.len_utf8();
    for (offset, ch) in text[body..].char_indices() {
        let at = body + offset;
        if !ch.is_whitespace() && ch != '\\' {
            let after = at + ch.len_utf8();
            if let Some(end) = closes(text, after) {
                return Some((start, after, end));
            }
        }
        if ch == '\n' || !not_double_dollar(text, at) {
            break;
        }
    }
    closes(text, body).map(|end| (start, body, end))
}

fn inline_math(text: &str, at: usize) -> Option<(usize, usize, usize)> {
    if !text[at..].starts_with("$$") || text[..at].ends_with('\\') {
        return None;
    }
    spaced_match(text, at + 2).or_else(|| tight_match(text, at + 2))
}

fn strip_block_line(line: &str, quote: usize, indent: usize) -> &str {
    let mut rest = line.strip_suffix('\r').unwrap_or(line);
    for _ in 0..quote {
        if let Some(used) = quote_marker(rest) {
            rest = &rest[used..];
        }
    }
    let strip = rest
        .bytes()
        .take(indent)
        .take_while(|byte| *byte == b' ')
        .count();
    &rest[strip..]
}

pub(crate) fn extract(markdown: &str) -> (String, Vec<MathSource>) {
    let mut code = Store::default();
    let text = protect_fenced_code(markdown, &mut code);
    let text = protect_inline_code(&text, &mut code);
    let mut math = Store::default();
    let mut sources = Vec::new();
    let read = |source: &str| decode_entities(code.restore(source).trim());

    let lines: Vec<&str> = text.split('\n').collect();
    let closers: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| math_close(line.strip_suffix('\r').unwrap_or(line)))
        .map(|(index, _)| index)
        .collect();
    let mut pointer = 0;
    let mut output = Vec::with_capacity(lines.len());
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        let Some(prefix) = math_open(line.strip_suffix('\r').unwrap_or(line)) else {
            output.push(line.to_owned());
            index += 1;
            continue;
        };
        while pointer < closers.len() && closers[pointer] < index + 2 {
            pointer += 1;
        }
        let Some(&close) = closers.get(pointer) else {
            output.push(line.to_owned());
            index += 1;
            continue;
        };
        let quote = prefix.matches('>').count();
        let indent = prefix.len() - prefix.trim_end_matches(' ').len();
        let body: Vec<&str> = lines[index + 1..close]
            .iter()
            .map(|line| strip_block_line(line, quote, indent))
            .collect();
        let key = math.key("MATH_BLOCK", String::new());
        sources.push(MathSource {
            key: key.clone(),
            source: read(&body.join("\n")),
            display: true,
        });
        let lead = "> ".repeat(quote).trim_end().to_owned();
        if quote > 0 {
            output.push(format!("{lead}\n{prefix}{key}\n{lead}"));
        } else {
            output.push(format!("\n{prefix}{key}\n"));
        }
        index = close + 1;
    }
    let text = output.join("\n");

    let mut replaced = String::with_capacity(text.len());
    let mut cursor = 0;
    let mut at = 0;
    while let Some(found) = text[at..].find("$$").map(|offset| at + offset) {
        match inline_math(&text, found) {
            Some((start, end, close)) => {
                let key = math.key("MATH_INLINE", String::new());
                sources.push(MathSource {
                    key: key.clone(),
                    source: read(&text[start..end]),
                    display: false,
                });
                replaced.push_str(&text[cursor..found]);
                replaced.push_str(&key);
                cursor = close;
                at = close;
            }
            None => at = found + 1,
        }
    }
    replaced.push_str(&text[cursor..]);
    (code.restore(&replaced), sources)
}

#[expect(
    clippy::expect_used,
    reason = "a constant pattern; the math error tests compile it"
)]
fn katex_js_message(message: &str) -> String {
    static MODE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    MODE.get_or_init(|| {
        regex::Regex::new(r"Can't use function (\S+) in (Math|Text) mode").expect("mode pattern")
    })
    .replace(message, |found: &regex::Captures| {
        format!(
            "Can't use function '{}' in {} mode",
            &found[1],
            found[2].to_ascii_lowercase()
        )
    })
    .into_owned()
}

fn render_source(context: &KatexContext, source: &MathSource) -> String {
    let lenient = Settings::builder()
        .display_mode(source.display)
        .throw_on_error(false)
        .build();
    let strict = Settings::builder().display_mode(source.display).build();
    let html = katex::render_to_string(context, &source.source, &lenient)
        .ok()
        .filter(|html| !html.starts_with("<span class=\"katex-error\""))
        .map_or_else(|| katex::render_to_string(context, &source.source, &strict), Ok)
        .unwrap_or_else(|error| {
        format!(
            "<span class=\"katex-error\" title=\"ParseError: {}\" style=\"color:#cc0000\">{}</span>",
            escape_html(&katex_js_message(&error.to_string())),
            escape_html(&source.source)
        )
    });
    if source.display {
        format!("<div class=\"mdrs-math mdrs-math--block\">{html}</div>")
    } else {
        html
    }
}

fn unwrap_blocks(html: &str) -> String {
    const OPENING: &str = "<div class=\"mdrs-math mdrs-math--block";
    let mut output = String::with_capacity(html.len());
    let mut cursor = 0;
    let mut from = 0;
    while let Some(start) = html[from..].find("<p>").map(|at| from + at) {
        let inner = start + 3;
        let block = html.len() - html[inner..].trim_start().len();
        let close = html[block..].starts_with(OPENING).then(|| {
            html[block..]
                .match_indices("</div>")
                .find_map(|(at, closing)| {
                    let div_end = block + at + closing.len();
                    let after = html.len() - html[div_end..].trim_start().len();
                    html[after..]
                        .starts_with("</p>")
                        .then_some((div_end, after))
                })
        });
        let Some((div_end, after)) = close.flatten() else {
            from = inner;
            continue;
        };
        output.push_str(&html[cursor..start]);
        output.push_str(&html[block..div_end]);
        cursor = after + "</p>".len();
        from = cursor;
    }
    output.push_str(&html[cursor..]);
    output
}

pub(crate) fn restore(html: &str, sources: &[MathSource]) -> Result<String, RenderError> {
    if sources.is_empty() {
        return Ok(html.to_owned());
    }
    thread_local! {
        static CONTEXT: KatexContext = KatexContext::default();
    }
    let mut rendered = Vec::with_capacity(sources.len());
    for source in sources {
        let html = CONTEXT.with(|context| render_source(context, source));
        crate::check_rendered_output_size(&html)?;
        rendered.push(html);
    }
    let mut output = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(at) = rest.find(OPEN) {
        output.push_str(&rest[..at]);
        rest = &rest[at..];
        let token_len = rest
            .find(CLOSE)
            .map_or(OPEN.len_utf8(), |end| end + CLOSE.len_utf8());
        let token = &rest[..token_len];
        let index = token
            .trim_end_matches(CLOSE)
            .rsplit('_')
            .next()
            .and_then(|number| number.parse::<usize>().ok());
        let known =
            index.filter(|&index| sources.get(index).is_some_and(|source| source.key == token));
        output.push_str(known.map_or(token, |index| rendered[index].as_str()));
        rest = &rest[token_len..];
    }
    output.push_str(rest);
    crate::check_rendered_output_size(&output)?;
    Ok(unwrap_blocks(&output))
}

#[cfg(test)]
mod tests {
    use super::extract;

    #[test]
    fn extracts_math_like_the_fixture() {
        let cases: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../tests/fixtures/math.json")).expect("fixture");
        for case in &cases {
            let source = case["source"].as_str().expect("source");
            let (markdown, sources) = extract(source);
            assert_eq!(
                markdown,
                case["markdown"].as_str().expect("markdown"),
                "{source:?}"
            );
            let expected: Vec<(String, String, bool)> = case["sources"]
                .as_array()
                .expect("sources")
                .iter()
                .map(|entry| {
                    (
                        entry["key"].as_str().expect("key").to_owned(),
                        entry["source"].as_str().expect("source").to_owned(),
                        entry["display"].as_bool().expect("display"),
                    )
                })
                .collect();
            let actual: Vec<(String, String, bool)> = sources
                .into_iter()
                .map(|entry| (entry.key, entry.source, entry.display))
                .collect();
            assert_eq!(actual, expected, "{source:?}");
        }
    }
}
