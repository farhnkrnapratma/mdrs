use std::fmt::Write as _;

use pulldown_cmark::{Alignment, CodeBlockKind, CowStr, Event, Tag, TagEnd};

use crate::containers::{attr, parse_attrs, strip_attrs};
use crate::markdown::encode_uri_component;
use crate::sanitize::escape_html;

const TASKS: [(char, &str, &str, &str); 7] = [
    (
        'x',
        "done",
        "Done",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="m9 12 2 2 4-4"/>"#,
    ),
    (
        '*',
        "in-progress",
        "In progress",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M12 8v8"/><path d="m8.5 14 7-4"/><path d="m8.5 10 7 4"/>"#,
    ),
    (
        '/',
        "failed",
        "Failed",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="m15 9-6 6"/><path d="m9 9 6 6"/>"#,
    ),
    (
        '-',
        "skipped",
        "Skipped",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><line x1="8" x2="16" y1="12" y2="12"/>"#,
    ),
    (
        '!',
        "important",
        "Important",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/>"#,
    ),
    (
        '?',
        "question",
        "Question",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><rect width="8" height="8" x="8" y="8" rx="1"/>"#,
    ),
    (
        ' ',
        "todo",
        "To do",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ),
];

enum Parent {
    List(usize),
    Item,
    Other,
}

fn loose_lists(events: &[Event<'_>]) -> Vec<bool> {
    let mut loose = Vec::new();
    let mut parents = Vec::new();
    for event in events {
        match event {
            Event::Start(Tag::List(_)) => {
                loose.push(false);
                parents.push(Parent::List(loose.len() - 1));
            }
            Event::Start(Tag::Item) => parents.push(Parent::Item),
            Event::Start(tag) => {
                if matches!(tag, Tag::Paragraph)
                    && matches!(parents.last(), Some(Parent::Item))
                    && let Some(Parent::List(id)) = parents.iter().rev().nth(1)
                {
                    loose[*id] = true;
                }
                parents.push(Parent::Other);
            }
            Event::End(_) => {
                parents.pop();
            }
            _ => {}
        }
    }
    loose
}

fn text_marker(text: &str) -> Option<(char, usize)> {
    let trimmed = text.trim_start();
    let rest = trimmed.strip_prefix('[')?;
    let marker = rest.chars().next()?;
    let marker = marker.to_ascii_lowercase();
    if !TASKS.iter().any(|(task, ..)| *task == marker) || !rest[1..].starts_with(']') {
        return None;
    }
    Some((marker, text.len() - trimmed.len() + 3))
}

fn task_status(events: &mut [Event<'_>], item: usize) -> Option<char> {
    let mut next = item + 1;
    if matches!(events.get(next), Some(Event::Start(Tag::Paragraph))) {
        next += 1;
    }
    match events.get(next)? {
        Event::TaskListMarker(checked) => {
            let status = if *checked { 'x' } else { ' ' };
            events[next] = Event::Text(CowStr::Borrowed(""));
            Some(status)
        }
        Event::Text(text) => {
            let (status, used) = text_marker(text)?;
            let rest = text[used..].trim_start().to_owned();
            events[next] = Event::Text(CowStr::from(rest));
            Some(status)
        }
        _ => None,
    }
}

fn html(markup: String) -> Event<'static> {
    Event::Html(CowStr::from(markup))
}

fn fence_mark(rest: &str) -> &str {
    let mut search = rest;
    let mut offset = 0;
    while let Some(found) = search.find("mark=") {
        let at = offset + found;
        if at == 0 || rest[..at].ends_with(char::is_whitespace) {
            let value = &rest[at + 5..];
            let end = value
                .find(|ch: char| !(ch.is_ascii_digit() || ch == '.' || ch == ','))
                .unwrap_or(value.len());
            if end > 0 {
                return &value[..end];
            }
        }
        offset = at + 5;
        search = &rest[offset..];
    }
    ""
}

fn highlighted_lines(spec: &str, total: usize) -> Vec<usize> {
    let number = |value: &str| {
        (!value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit()))
            .then(|| value.parse::<usize>().unwrap_or(usize::MAX))
    };
    let mut lines = Vec::new();
    for part in spec.split(',').map(str::trim) {
        if let Some((start, end)) = part.split_once("..")
            && let (Some(start), Some(end)) = (number(start), number(end))
        {
            lines.extend(start.max(1)..=end.min(total));
        } else if let Some(line) = number(part).filter(|line| (1..=total).contains(line)) {
            lines.push(line);
        }
    }
    lines.sort_unstable();
    lines.dedup();
    lines
}

fn code_block(info: &str, text: &str) -> String {
    let trimmed = info.trim();
    let lang_end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
    let lang = trimmed[..lang_end].to_lowercase();
    let rest = &trimmed[lang_end..];
    if lang == "mermaid" {
        return format!(
            "<div class=\"mdrs-mermaid\"><div class=\"mdrs-mermaid-display\"><div class=\"mdrs-mermaid-loading\"><span class=\"mdrs-spinner\"></span><span>Rendering diagram…</span></div></div><div class=\"mdrs-mermaid-source\" hidden data-mdrs-source=\"{}\"></div></div>\n",
            encode_uri_component(text)
        );
    }
    if lang == "chart" {
        return format!(
            "<div class=\"mdrs-chart\" data-mdrs-chart=\"{}\"><div class=\"mdrs-chart-loading\"><span class=\"mdrs-spinner\"></span>Loading chart visualization…</div></div>\n",
            encode_uri_component(text)
        );
    }
    let attrs = parse_attrs(rest);
    let filename = attr(&attrs, "filename").map_or("", str::trim);
    let stripped = strip_attrs(rest);
    let total = text.strip_suffix('\n').unwrap_or(text).split('\n').count();
    let lines = highlighted_lines(fence_mark(&stripped), total);
    let mut pre = String::new();
    if !lines.is_empty() {
        let joined: Vec<String> = lines.iter().map(usize::to_string).collect();
        let _ = write!(pre, " data-mdrs-highlight-lines=\"{}\"", joined.join(","));
    }
    if !filename.is_empty() {
        let _ = write!(
            pre,
            " data-mdrs-filename=\"{}\"",
            crate::sanitize::escape_attr(filename)
        );
    }
    let class = if lang.is_empty() {
        String::new()
    } else {
        format!(" class=\"language-{}\"", escape_html(&lang))
    };
    let code = if text.is_empty() {
        String::new()
    } else {
        format!("{}\n", escape_html(text.strip_suffix('\n').unwrap_or(text)))
    };
    format!("<pre{pre}><code{class}>{code}</code></pre>\n")
}

fn map_code_blocks(events: Vec<Event<'_>>) -> Vec<Event<'_>> {
    let mut out = Vec::with_capacity(events.len());
    let mut block: Option<(String, String)> = None;
    for event in events {
        match event {
            Event::Start(Tag::CodeBlock(kind)) => {
                let info = match kind {
                    CodeBlockKind::Fenced(info) => info.to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                block = Some((info, String::new()));
            }
            Event::End(TagEnd::CodeBlock) => {
                let (info, text) = block.take().unwrap_or_default();
                let text = match text.strip_suffix('\n') {
                    Some(body) if !body.is_empty() && !body.ends_with('\n') => body,
                    _ => &text,
                };
                out.push(Event::Html(CowStr::from(code_block(&info, text))));
            }
            Event::Text(text) => match block.as_mut() {
                Some((_, body)) => body.push_str(&text),
                None => out.push(Event::Text(text)),
            },
            other => out.push(other),
        }
    }
    out
}

pub(crate) fn map_blocks(events: Vec<Event<'_>>) -> Vec<Event<'_>> {
    let mut events = map_code_blocks(events);
    let loose = loose_lists(&events);
    let mut lists = 0;
    let mut closers: Vec<&str> = Vec::new();
    let mut kinds: Vec<bool> = Vec::new();
    let mut aligns: Vec<Alignment> = Vec::new();
    let mut head = false;
    let mut column = 0;
    let mut body_open = false;
    let mut out = Vec::with_capacity(events.len());
    for index in 0..events.len() {
        let event = match &events[index] {
            Event::Start(Tag::List(start)) => {
                let kind = if start.is_some() {
                    "ordered"
                } else {
                    "unordered"
                };
                let tag = if start.is_some() { "ol" } else { "ul" };
                let start = start
                    .filter(|start| *start != 1)
                    .map_or(String::new(), |start| format!(" start=\"{start}\""));
                let loose = if loose[lists] {
                    " mdrs-list--loose"
                } else {
                    ""
                };
                lists += 1;
                kinds.push(tag == "ol");
                html(format!(
                    "<{tag}{start} class=\"mdrs-list mdrs-list--{kind}{loose}\">\n"
                ))
            }
            Event::End(TagEnd::List(ordered)) => {
                kinds.pop();
                html(format!("</{}>\n", if *ordered { "ol" } else { "ul" }))
            }
            Event::Start(Tag::Item) => {
                let ordered = kinds.last().copied().unwrap_or(false);
                if let Some(status) = task_status(&mut events, index) {
                    let (_, name, label, icon) = TASKS
                        .iter()
                        .find(|(task, ..)| *task == status)
                        .expect("known task state");
                    closers.push("</div></li>\n");
                    html(format!(
                        "<li class=\"mdrs-list-item mdrs-task mdrs-task--{name}\"><span class=\"mdrs-task-icon\" aria-hidden=\"true\"><svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" class=\"mdrs-icon\">{icon}</svg></span><span class=\"mdrs-sr-only\">{label}: </span><div class=\"mdrs-task-content\">"
                    ))
                } else if ordered {
                    closers.push("</li>\n");
                    html("<li class=\"mdrs-list-item\">".to_owned())
                } else {
                    closers.push("</div></li>\n");
                    html("<li class=\"mdrs-list-item\"><span class=\"mdrs-list-marker\" aria-hidden=\"true\"></span><div class=\"mdrs-list-content\">".to_owned())
                }
            }
            Event::End(TagEnd::Item) => html(closers.pop().unwrap_or("</li>\n").to_owned()),
            Event::Start(Tag::Table(columns)) => {
                aligns.clone_from(columns);
                body_open = false;
                html("<div class=\"mdrs-table\">\n<table>\n".to_owned())
            }
            Event::End(TagEnd::Table) => {
                let tbody = if body_open { "</tbody>" } else { "" };
                html(format!("{tbody}</table>\n</div>\n"))
            }
            Event::Start(Tag::TableHead) => {
                head = true;
                column = 0;
                html("<thead>\n<tr>\n".to_owned())
            }
            Event::End(TagEnd::TableHead) => {
                head = false;
                html("</tr>\n</thead>\n".to_owned())
            }
            Event::Start(Tag::TableRow) => {
                column = 0;
                let tbody = if body_open { "" } else { "<tbody>" };
                body_open = true;
                html(format!("{tbody}<tr>\n"))
            }
            Event::End(TagEnd::TableRow) => html("</tr>\n".to_owned()),
            Event::Start(Tag::TableCell) => {
                let tag = if head { "th" } else { "td" };
                let align = match aligns.get(column) {
                    Some(Alignment::Left) => " align=\"left\"",
                    Some(Alignment::Center) => " align=\"center\"",
                    Some(Alignment::Right) => " align=\"right\"",
                    _ => "",
                };
                column += 1;
                html(format!("<{tag}{align}>"))
            }
            Event::End(TagEnd::TableCell) => {
                html(format!("</{}>\n", if head { "th" } else { "td" }))
            }
            Event::Text(text) if text.is_empty() => continue,
            _ => std::mem::replace(&mut events[index], Event::SoftBreak),
        };
        out.push(event);
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::render_markdown;

    #[test]
    fn renders_lists_and_task_markers_like_the_reference() {
        let html = render_markdown(
            "- [q] not a task\n- *emphasis* first\n- [X] upper\n\n3. three\n4. [?] four\n",
        )
        .unwrap();
        assert!(
            html.contains("<div class=\"mdrs-list-content\">[q] not a task</div>"),
            "{html}"
        );
        assert!(html.contains("<div class=\"mdrs-list-content\"><em>emphasis</em> first</div>"));
        assert!(html.contains("mdrs-task--done"));
        assert!(html.contains("<ol start=\"3\" class=\"mdrs-list mdrs-list--ordered\">"));
        assert!(html.contains("mdrs-task--question"));
    }

    #[test]
    fn renders_header_only_tables_with_unaligned_columns() {
        let html = render_markdown("| a | b |\n| --- | :-: |\n").unwrap();
        assert!(html.contains("<th>a</th>"), "{html}");
        assert!(html.contains("<th align=\"center\">b</th>"));
        assert!(!html.contains("<tbody>"));
    }
}
