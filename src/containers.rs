use std::fmt::Write as _;

use crate::inline::EXTERNAL_LINK_SVG;
use crate::sanitize::{escape_attr, escape_html, sanitize_url};

const MAX_CONTAINER_DEPTH: usize = 16;
const OPEN: char = '\u{e000}';
const CLOSE: char = '\u{e001}';

type Attrs = Vec<(String, String)>;

struct Tab {
    attrs: Attrs,
    open_line: String,
    lines: Vec<String>,
}

struct Frame {
    name: String,
    attrs: Attrs,
    open_line: String,
    quote: usize,
    indent: usize,
    lines: Vec<String>,
    tabs: Vec<Tab>,
    in_tab: bool,
}

impl Frame {
    fn new(name: String, attrs: Attrs, open_line: String, quote: usize, indent: usize) -> Self {
        Self {
            name,
            attrs,
            open_line,
            quote,
            indent,
            lines: Vec::new(),
            tabs: Vec::new(),
            in_tab: false,
        }
    }

    fn target(&mut self) -> &mut Vec<String> {
        match self.tabs.last_mut() {
            Some(tab) if self.in_tab => &mut tab.lines,
            _ => &mut self.lines,
        }
    }

    fn attr(&self, name: &str) -> Option<&str> {
        attr(&self.attrs, name)
    }
}

pub(crate) fn attr<'a>(attrs: &'a Attrs, name: &str) -> Option<&'a str> {
    attrs
        .iter()
        .rev()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
}

fn is_word(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}

fn attr_matches(source: &str) -> Vec<(usize, usize, String, String)> {
    let mut attrs = Vec::new();
    let mut index = 0;
    while index < source.len() {
        let rest = &source[index..];
        let step = rest.chars().next().map_or(1, char::len_utf8);
        if !rest.starts_with(|ch: char| ch.is_ascii_alphabetic()) {
            index += step;
            continue;
        }
        let name_len = rest
            .find(|ch: char| !(is_word(ch) || ch == '-'))
            .unwrap_or(rest.len());
        let Some(body) = rest[name_len..].strip_prefix("=\"") else {
            index += step;
            continue;
        };
        let mut value = String::new();
        let mut chars = body.char_indices();
        let mut end = None;
        while let Some((at, ch)) = chars.next() {
            match ch {
                '"' => {
                    end = Some(at);
                    break;
                }
                '\\' => match chars.next() {
                    Some((_, '\n')) | None => break,
                    Some((_, escaped @ ('"' | '\\'))) => value.push(escaped),
                    Some((_, other)) => {
                        value.push('\\');
                        value.push(other);
                    }
                },
                _ => value.push(ch),
            }
        }
        let Some(end) = end else {
            index += step;
            continue;
        };
        let length = name_len + 2 + end + 1;
        attrs.push((
            index,
            index + length,
            rest[..name_len].to_ascii_lowercase(),
            value,
        ));
        index += length;
    }
    attrs
}

pub(crate) fn parse_attrs(source: &str) -> Attrs {
    attr_matches(source)
        .into_iter()
        .map(|(_, _, name, value)| (name, value))
        .collect()
}

pub(crate) fn strip_attrs(source: &str) -> String {
    let mut output = String::with_capacity(source.len());
    let mut cursor = 0;
    for (start, end, ..) in attr_matches(source) {
        output.push_str(&source[cursor..start]);
        cursor = end;
    }
    output.push_str(&source[cursor..]);
    output
}

struct Store(Vec<String>);

impl Store {
    fn key(&mut self, kind: &str, value: String) -> String {
        let key = format!("{OPEN}{kind}_{}{CLOSE}", self.0.len());
        self.0.push(value);
        key
    }

    fn restore(&self, text: &str) -> String {
        let mut output = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(at) = rest.find(OPEN) {
            output.push_str(&rest[..at]);
            let close = rest[at..].find(CLOSE).map_or(rest.len(), |end| at + end);
            let number = rest[at..close].rsplit('_').next().unwrap_or_default();
            output.push_str(&self.0[number.parse::<usize>().unwrap_or_default()]);
            rest = &rest[close + CLOSE.len_utf8()..];
        }
        output.push_str(rest);
        output
    }
}

fn fence_open(line: &str) -> Option<(char, usize)> {
    let trimmed = line.trim_start_matches([' ', '\t']);
    let marker = trimmed
        .chars()
        .next()
        .filter(|ch| matches!(ch, '`' | '~'))?;
    let count = trimmed.chars().take_while(|ch| *ch == marker).count();
    (count >= 3).then_some((marker, count))
}

fn fence_closes(line: &str, marker: char, count: usize) -> bool {
    let trimmed = line
        .trim_start_matches([' ', '\t'])
        .trim_end_matches('\r')
        .trim_end_matches([' ', '\t']);
    trimmed.chars().count() >= count && trimmed.chars().all(|ch| ch == marker)
}

fn protect_fenced_code(text: &str, store: &mut Store) -> String {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut output = Vec::with_capacity(lines.len());
    let mut index = 0;
    while index < lines.len() {
        let Some((marker, count)) = fence_open(lines[index]) else {
            output.push(lines[index].to_owned());
            index += 1;
            continue;
        };
        let mut close = index + 1;
        while close < lines.len() && !fence_closes(lines[close], marker, count) {
            close += 1;
        }
        let end = close.min(lines.len() - 1);
        output.push(store.key("FENCED_CODE", lines[index..=end].join("\n")));
        index = end + 1;
    }
    output.join("\n")
}

fn protect_inline_code(text: &str, store: &mut Store) -> String {
    let mut lines = Vec::new();
    for line in text.split('\n') {
        if !line.contains('`') {
            lines.push(line.to_owned());
            continue;
        }
        let mut runs = Vec::new();
        let mut at = 0;
        while let Some(start) = line[at..].find('`').map(|found| at + found) {
            let end = start
                + line[start..]
                    .find(|ch| ch != '`')
                    .unwrap_or(line.len() - start);
            runs.push((start, end));
            at = end;
        }
        let mut output = String::with_capacity(line.len());
        let mut cursor = 0;
        let mut index = 0;
        while index < runs.len() {
            let (start, end) = runs[index];
            let Some(close) =
                (index + 1..runs.len()).find(|&other| runs[other].1 - runs[other].0 == end - start)
            else {
                index += 1;
                continue;
            };
            output.push_str(&line[cursor..start]);
            output.push_str(&store.key("INLINE_CODE", line[start..runs[close].1].to_owned()));
            cursor = runs[close].1;
            index = close + 1;
        }
        output.push_str(&line[cursor..]);
        lines.push(output);
    }
    lines.join("\n")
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

fn split_line_prefix(line: &str) -> (usize, usize, &str) {
    let mut rest = line;
    let mut quote = 0;
    while let Some(used) = quote_marker(rest) {
        quote += 1;
        rest = &rest[used..];
    }
    let indent = rest
        .bytes()
        .take(3)
        .take_while(|byte| *byte == b' ')
        .count();
    (quote, indent, &rest[indent..])
}

fn strip_frame_prefix<'a>(line: &'a str, frame: &Frame) -> Option<&'a str> {
    let mut rest = line;
    for _ in 0..frame.quote {
        match quote_marker(rest) {
            Some(used) => rest = &rest[used..],
            None if rest.trim().is_empty() => return Some(""),
            None => return None,
        }
    }
    let strip = rest
        .bytes()
        .take(frame.indent)
        .take_while(|byte| *byte == b' ')
        .count();
    Some(&rest[strip..])
}

fn apply_frame_prefix(lines: Vec<String>, frame: &Frame) -> Vec<String> {
    let quote = "> ".repeat(frame.quote);
    let padding = " ".repeat(frame.indent);
    lines
        .into_iter()
        .map(|line| {
            if line.is_empty() {
                quote.trim_end().to_owned()
            } else {
                format!("{quote}{padding}{line}")
            }
        })
        .collect()
}

fn directive_error(message: &str) -> String {
    format!(
        "<span class=\"mdrs-define-error\">{}</span>",
        escape_attr(message)
    )
}

fn trim_block(lines: &[String]) -> String {
    let joined = lines.join("\n");
    let mut start = 0;
    while let Some(newline) = joined[start..].find('\n') {
        if joined[start..start + newline]
            .trim_matches([' ', '\t'])
            .is_empty()
        {
            start += newline + 1;
        } else {
            break;
        }
    }
    joined[start..].trim_end().to_owned()
}

fn is_name(value: &str) -> bool {
    value.starts_with(|ch: char| ch.is_ascii_alphabetic())
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphabetic() || ch == '-')
}

fn directive<'a>(rest: &'a str, prefix: &str) -> Option<(&'a str, &'a str)> {
    let body = rest.strip_prefix(prefix)?;
    let name_end = body.find([' ', '\t']).unwrap_or(body.len());
    let (name, tail) = body.split_at(name_end);
    Some((name, tail.trim_start_matches([' ', '\t'])))
}

fn container_open(rest: &str) -> Option<(String, &str)> {
    let (name, attrs) = directive(rest, ":::")?;
    is_name(name).then(|| (name.to_ascii_lowercase(), attrs))
}

fn tab_open(rest: &str) -> Option<&str> {
    let (name, attrs) = directive(rest, "::")?;
    name.eq_ignore_ascii_case("tab").then_some(attrs)
}

fn is_close(rest: &str, prefix: &str) -> bool {
    rest.strip_prefix(prefix)
        .is_some_and(|tail| tail.trim_matches([' ', '\t']).is_empty())
}

fn is_note(name: &str) -> bool {
    matches!(name, "note" | "tip" | "important" | "warning" | "caution")
}

fn is_tab_container(name: &str) -> bool {
    matches!(name, "tabs" | "snippets")
}

fn is_block_container(name: &str) -> bool {
    is_note(name) || is_tab_container(name) || matches!(name, "callout" | "details" | "steps")
}

fn note_title(kind: &str) -> &'static str {
    match kind {
        "note" => "Note",
        "tip" => "Tip",
        "important" => "Important",
        "warning" => "Warning",
        _ => "Caution",
    }
}

fn render_tabs(frame: &Frame) -> String {
    let name = &frame.name;
    if frame.tabs.is_empty() {
        return directive_error(&format!(":::{name} requires at least one ::tab"));
    }
    if frame
        .tabs
        .iter()
        .any(|tab| attr(&tab.attrs, "label").is_none_or(|label| label.trim().is_empty()))
    {
        return directive_error(&format!("Every ::tab in :::{name} requires label=\"...\""));
    }
    let snippets = name == "snippets";
    let block = if snippets {
        "mdrs-snippets"
    } else {
        "mdrs-tabs"
    };
    let mut buttons = String::new();
    let mut panels = String::new();
    for (index, tab) in frame.tabs.iter().enumerate() {
        let selected = index == 0;
        let label = escape_attr(attr(&tab.attrs, "label").unwrap_or_default());
        let icon = attr(&tab.attrs, "icon").map_or(String::new(), icon_markup);
        let _ = write!(
            buttons,
            "<button type=\"button\" role=\"tab\" class=\"mdrs-tab{}\" data-mdrs-tab-label=\"{label}\" aria-selected=\"{selected}\">{icon}{label}</button>",
            if selected { " mdrs-is-active" } else { "" },
        );
        let _ = write!(
            panels,
            "<div role=\"tabpanel\" class=\"mdrs-tab-panel\"{}>\n\n{}\n\n</div>",
            if selected { "" } else { " hidden" },
            trim_block(&tab.lines)
        );
    }
    let key = if snippets {
        frame.attr("key").unwrap_or_default()
    } else {
        ""
    };
    let key_attr = if key.is_empty() {
        String::new()
    } else {
        format!(" data-mdrs-tab-key=\"{}\"", escape_attr(key))
    };
    let actions = if snippets {
        format!("\n    <div class=\"{block}-actions\"></div>")
    } else {
        String::new()
    };
    let hljs = if snippets { " hljs" } else { "" };
    format!(
        "<div class=\"{block}\"{key_attr}>\n  <div class=\"{block}-header{hljs}\" role=\"tablist\">\n    <div class=\"{block}-nav\">\n      {buttons}\n    </div>{actions}\n  </div>\n  <div class=\"{block}-body\">\n    {panels}\n  </div>\n</div>"
    )
}

fn render_container(frame: &Frame) -> String {
    let content = trim_block(&frame.lines);
    let name = frame.name.as_str();
    if is_note(name) {
        return format!(
            "<div class=\"mdrs-alert mdrs-alert--{name}\">\n  <div class=\"mdrs-alert-title\">\n    {}\n    <span>{}</span>\n  </div>\n  <div class=\"mdrs-alert-content\">\n\n{content}\n\n</div>\n</div>",
            note_icon(name),
            note_title(name)
        );
    }
    match name {
        "callout" => {
            let Some(title) = frame
                .attr("title")
                .map(str::trim)
                .filter(|title| !title.is_empty())
            else {
                return directive_error(":::callout requires title=\"...\"");
            };
            let icon = frame.attr("icon").map_or(String::new(), icon_markup);
            format!(
                "<div class=\"mdrs-callout\">\n  <div class=\"mdrs-callout-title\">\n    {icon}<span>{}</span>\n  </div>\n  <div class=\"mdrs-callout-content\">\n\n{content}\n\n</div>\n</div>",
                escape_attr(title)
            )
        }
        "details" => {
            let Some(summary) = frame
                .attr("summary")
                .map(str::trim)
                .filter(|summary| !summary.is_empty())
            else {
                return directive_error(":::details requires summary=\"...\"");
            };
            format!(
                "<details>\n<summary>{}</summary>\n\n{content}\n\n</details>",
                escape_attr(summary)
            )
        }
        "steps" => format!("<div class=\"mdrs-steps\">\n\n{content}\n\n</div>"),
        _ => render_tabs(frame),
    }
}

fn strip_scheme(url: &str) -> Option<&str> {
    let lower = url.get(..8).unwrap_or(url).to_ascii_lowercase();
    if lower.starts_with("https://") {
        Some(&url[8..])
    } else if lower.starts_with("http://") {
        Some(&url[7..])
    } else {
        None
    }
}

fn strip_ci<'a>(value: &'a str, prefix: &str) -> Option<&'a str> {
    value
        .get(..prefix.len())
        .filter(|head| head.eq_ignore_ascii_case(prefix))
        .map(|_| &value[prefix.len()..])
}

fn embed_id(value: &str) -> Option<&str> {
    let end = value
        .find(|ch: char| !(is_word(ch) || ch == '-'))
        .unwrap_or(value.len());
    (end > 0).then(|| &value[..end])
}

fn youtube_id(url: &str) -> Option<&str> {
    let rest = strip_scheme(url)?;
    let rest = strip_ci(rest, "www.")
        .or_else(|| strip_ci(rest, "m."))
        .unwrap_or(rest);
    if let Some(path) = strip_ci(rest, "youtube.com/") {
        if let Some(query) = strip_ci(path, "watch?") {
            let segment_end = query
                .find(|ch: char| ch.is_whitespace() || ch == '#')
                .unwrap_or(query.len());
            let ampersands = query[..segment_end]
                .match_indices('&')
                .map(|(at, _)| at + 1);
            let mut starts: Vec<usize> = ampersands.collect();
            starts.reverse();
            starts.push(0);
            return starts
                .into_iter()
                .find_map(|start| strip_ci(&query[start..], "v=").and_then(embed_id));
        }
        return strip_ci(path, "shorts/")
            .or_else(|| strip_ci(path, "embed/"))
            .and_then(embed_id);
    }
    strip_ci(rest, "youtu.be/").and_then(embed_id)
}

fn codepen_ids(url: &str) -> Option<(&str, &str)> {
    let rest = strip_ci(strip_scheme(url)?, "codepen.io/")?;
    let user = embed_id(rest)?;
    let pen = embed_id(strip_ci(&rest[user.len()..], "/pen/")?)?;
    Some((user, pen))
}

fn render_embed(attrs: &Attrs) -> String {
    let Some(url) = attr(attrs, "url")
        .map(str::trim)
        .filter(|url| !url.is_empty())
    else {
        return directive_error(":::embed requires url=\"...\"");
    };
    let embed = youtube_id(url)
        .map(|id| format!("https://www.youtube.com/embed/{id}"))
        .or_else(|| {
            codepen_ids(url).map(|(user, pen)| {
                format!("https://codepen.io/{user}/embed/{pen}?default-tab=result")
            })
        });
    let Some(embed) = embed else {
        return match sanitize_url(url).filter(|href| strip_scheme(href).is_some()) {
            Some(href) => format!(
                "<a href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\" class=\"mdrs-external-link\">{}{EXTERNAL_LINK_SVG}</a>",
                escape_html(href),
                escape_attr(url)
            ),
            None => escape_attr(url),
        };
    };
    format!(
        "<div class=\"mdrs-embed\"><iframe src=\"{embed}\" loading=\"lazy\" allowfullscreen title=\"Embedded content\"></iframe></div>"
    )
}

struct Parser {
    stack: Vec<Frame>,
}

impl Parser {
    fn top(&mut self) -> &mut Frame {
        self.stack.last_mut().expect("root frame")
    }

    fn close_frame(&mut self) {
        let frame = self.stack.pop().expect("frame");
        let mut lines = vec![String::new()];
        lines.extend(render_container(&frame).split('\n').map(str::to_owned));
        lines.push(String::new());
        let lines = apply_frame_prefix(lines, &frame);
        self.top().target().extend(lines);
    }

    fn close_literal(&mut self) {
        let mut frame = self.stack.pop().expect("frame");
        let mut lines = vec![std::mem::take(&mut frame.open_line)];
        lines.append(&mut frame.lines);
        for tab in &mut frame.tabs {
            lines.push(std::mem::take(&mut tab.open_line));
            lines.append(&mut tab.lines);
        }
        let lines = apply_frame_prefix(lines, &frame);
        self.top().target().extend(lines);
    }

    fn resolve_line<'a>(&mut self, raw: &'a str) -> &'a str {
        loop {
            let mut line = raw;
            let mut broken = None;
            for (depth, frame) in self.stack.iter().enumerate().skip(1) {
                match strip_frame_prefix(line, frame) {
                    Some(next) => line = next,
                    None => {
                        broken = Some(depth);
                        break;
                    }
                }
            }
            let Some(broken) = broken else {
                return line;
            };
            while self.stack.len() > broken {
                self.close_literal();
            }
        }
    }
}

pub(crate) fn parse(markdown: &str) -> String {
    let source = markdown.replace([OPEN, CLOSE], "");
    let mut store = Store(Vec::new());
    let text = protect_fenced_code(&source, &mut store);
    let text = protect_inline_code(&text, &mut store);
    let attr_source = |value: &str| parse_attrs(&store.restore(value));
    let mut parser = Parser {
        stack: vec![Frame::new(String::new(), Vec::new(), String::new(), 0, 0)],
    };
    for raw in text.split('\n') {
        let line = parser.resolve_line(raw);
        let bare = line.strip_suffix('\r').unwrap_or(line);
        let (quote, indent, rest) = split_line_prefix(bare);
        let depth = parser.stack.len();
        let current = parser.top();
        if quote == 0 && is_tab_container(&current.name) {
            let open = tab_open(rest);
            if open.is_some() || (current.in_tab && is_close(rest, "::")) {
                current.in_tab = false;
                if let Some(attrs) = open {
                    current.tabs.push(Tab {
                        attrs: attr_source(attrs),
                        open_line: line.to_owned(),
                        lines: Vec::new(),
                    });
                    current.in_tab = true;
                }
                continue;
            }
        }
        if quote == 0 && is_close(rest, ":::") {
            if depth == 1 {
                current.lines.push(line.to_owned());
            } else if is_block_container(&current.name) {
                parser.close_frame();
            } else {
                parser.close_literal();
                parser.top().target().push(line.to_owned());
            }
            continue;
        }
        let open = (depth <= MAX_CONTAINER_DEPTH)
            .then(|| container_open(rest))
            .flatten();
        if let Some((name, attrs)) = open {
            let frame = Frame::new(name, attr_source(attrs), line.to_owned(), quote, indent);
            if frame.name == "embed" {
                let lines = apply_frame_prefix(
                    vec![String::new(), render_embed(&frame.attrs), String::new()],
                    &frame,
                );
                parser.top().target().extend(lines);
            } else {
                parser.stack.push(frame);
            }
            continue;
        }
        current.target().push(line.to_owned());
    }
    while parser.stack.len() > 1 {
        parser.close_literal();
    }
    let root = parser.stack.pop().expect("root frame");
    let mut output = store.restore(&root.lines.join("\n"));
    output.push('\n');
    output
}

fn note_icon(kind: &str) -> &'static str {
    match kind {
        "note" => {
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="mdrs-icon mdrs-icon-info"><circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><path d="M12 8h.01"/></svg>"#
        }
        "tip" => {
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="mdrs-icon mdrs-icon-lightbulb"><path d="M15 14c.2-1 .7-1.7 1.5-2.5 1-.9 1.5-2.2 1.5-3.5A6 6 0 0 0 6 8c0 1 .2 2.2 1.5 3.5.7.7 1.3 1.5 1.5 2.5"/><path d="M9 18h6"/><path d="M10 22h4"/></svg>"#
        }
        "important" => {
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="mdrs-icon mdrs-icon-message-square-warning"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/><path d="M12 7v2"/><path d="M12 13h.01"/></svg>"#
        }
        "warning" => {
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="mdrs-icon mdrs-icon-alert-triangle"><path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z"/><line x1="12" x2="12" y1="9" y2="13"/><line x1="12" x2="12.01" y1="17" y2="17"/></svg>"#
        }
        _ => {
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="mdrs-icon mdrs-icon-circle-alert"><circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/></svg>"#
        }
    }
}

fn icon_markup(name: &str) -> String {
    let name = name.trim().to_ascii_lowercase();
    if name.is_empty()
        || !name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-')
    {
        return String::new();
    }
    format!("<span class=\"mdrs-icon mdrs-icon-{name}\" aria-hidden=\"true\"></span>")
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn expands_containers_like_the_typescript_engine() {
        let cases: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../tests/fixtures/containers.json"))
                .expect("fixture");
        for case in &cases {
            let source = case["source"].as_str().expect("source");
            let expected = format!("{}\n", case["markdown"].as_str().expect("markdown"));
            assert_eq!(parse(source), expected, "{source:?}");
        }
    }

    #[test]
    fn drops_placeholder_characters_from_the_source() {
        assert_eq!(
            parse("a\u{e000}FENCED_CODE_0\u{e001}b"),
            "aFENCED_CODE_0b\n"
        );
    }
}
