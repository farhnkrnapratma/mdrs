use std::fmt::Write as _;

const MARKER: &str = "<div class=\"mdrs-steps\"";

fn word_boundary(text: &str, at: usize) -> bool {
    text[at..]
        .chars()
        .next()
        .is_none_or(|ch| !(ch.is_alphanumeric() || ch == '_'))
}

fn strip_class_attrs(attrs: &str) -> String {
    let mut output = String::with_capacity(attrs.len());
    let mut rest = attrs;
    while let Some(start) = rest.find("class=\"") {
        let Some(end) = rest[start + 7..].find('"').map(|end| start + 7 + end + 1) else {
            break;
        };
        output.push_str(rest[..start].trim_end());
        rest = &rest[end..];
    }
    output.push_str(rest);
    output
}

fn find_tag(text: &str, from: usize, names: &[&str]) -> Option<(usize, usize)> {
    let mut cursor = from;
    while let Some(found) = text[cursor..].find('<').map(|at| cursor + at) {
        for (index, name) in names.iter().enumerate() {
            let end = found + 1 + name.len();
            if text[found + 1..].starts_with(name) && word_boundary(text, end) {
                return Some((found, index));
            }
        }
        cursor = found + 1;
    }
    None
}

fn step_items(content: &str) -> String {
    let mut output = String::with_capacity(content.len());
    let mut rest = content;
    while let Some(start) = rest.find("<li") {
        let tail = &rest[start + 3..];
        let Some(open_end) = tail.find('>') else {
            break;
        };
        let body = &tail[open_end + 1..];
        let Some(close) = body.find("</li>") else {
            break;
        };
        output.push_str(&rest[..start]);
        let mut item = body[..close].to_owned();
        while let Some(marker) = item.find("<span class=\"mdrs-list-marker\"") {
            let Some(end) = item[marker..]
                .find('>')
                .filter(|end| item[marker + end + 1..].starts_with("</span>"))
            else {
                break;
            };
            item.replace_range(marker..marker + end + 1 + "</span>".len(), "");
        }
        let _ = write!(
            output,
            "<li{} class=\"mdrs-step\">{}</li>",
            strip_class_attrs(&tail[..open_end]),
            item.trim()
        );
        rest = &body[close + "</li>".len()..];
    }
    output.push_str(rest);
    output
}

fn step_lists(inner: &str) -> String {
    let mut output = String::with_capacity(inner.len());
    let mut cursor = 0;
    let mut from = 0;
    while let Some((start, index)) = find_tag(inner, from, &["ol", "ul"]) {
        let tag = ["ol", "ul"][index];
        let after = start + 1 + tag.len();
        let Some(open_end) = inner[after..].find('>').map(|end| after + end) else {
            break;
        };
        let closing = format!("</{tag}>");
        let Some(close) = inner[open_end + 1..]
            .find(&closing)
            .map(|end| open_end + 1 + end)
        else {
            from = start + 1;
            continue;
        };
        output.push_str(&inner[cursor..start]);
        let _ = write!(
            output,
            "<ol{} class=\"mdrs-steps-list\">{}</ol>",
            strip_class_attrs(&inner[after..open_end]),
            step_items(&inner[open_end + 1..close])
        );
        cursor = close + closing.len();
        from = cursor;
    }
    output.push_str(&inner[cursor..]);
    output
}

fn step_sections(inner: &str) -> String {
    let mut starts = Vec::new();
    let mut from = 0;
    while let Some((start, _)) = find_tag(inner, from, &["h2", "h3", "h4"]) {
        if start > 0 {
            starts.push(start);
        }
        from = start + 1;
    }
    let mut parts = Vec::new();
    let mut previous = 0;
    for start in starts {
        parts.push(&inner[previous..start]);
        previous = start;
    }
    parts.push(&inner[previous..]);
    let is_heading =
        |part: &str| find_tag(part.trim(), 0, &["h2", "h3", "h4"]).is_some_and(|(at, _)| at == 0);
    let intro = if !parts[0].is_empty() && !is_heading(parts[0]) {
        parts.remove(0)
    } else {
        ""
    };
    let steps: Vec<String> = parts
        .iter()
        .filter(|part| !part.trim().is_empty())
        .map(|part| format!("<div class=\"mdrs-step\">{}</div>", part.trim()))
        .collect();
    format!("{intro}{}", steps.join("\n"))
}

pub(crate) fn parse_steps(html: &str) -> String {
    let mut output = String::with_capacity(html.len());
    let mut cursor = 0;
    while let Some(start) = html[cursor..].find(MARKER).map(|at| cursor + at) {
        output.push_str(&html[cursor..start]);
        let Some(open_end) = html[start..].find('>').map(|end| start + end) else {
            output.push_str(&html[start..]);
            return output;
        };
        let mut depth = 1;
        let mut position = open_end + 1;
        let close = loop {
            let Some(next_close) = html[position..].find("</div>").map(|at| position + at) else {
                break None;
            };
            match html[position..].find("<div").map(|at| position + at) {
                Some(next_open) if next_open < next_close => {
                    depth += 1;
                    position = next_open + 4;
                }
                _ => {
                    depth -= 1;
                    if depth == 0 {
                        break Some(next_close);
                    }
                    position = next_close + 6;
                }
            }
        };
        let Some(close) = close else {
            output.push_str(&html[start..]);
            return output;
        };
        let inner = html[open_end + 1..close].trim();
        let processed = if find_tag(inner, 0, &["ol", "ul"]).is_some() {
            step_lists(inner)
        } else if find_tag(inner, 0, &["h2", "h3", "h4"]).is_some() {
            step_sections(inner)
        } else {
            inner.to_owned()
        };
        output.push_str(&html[start..=open_end]);
        output.push('\n');
        output.push_str(&processed);
        output.push_str("\n</div>");
        cursor = close + 6;
    }
    output.push_str(&html[cursor..]);
    output
}

#[cfg(test)]
mod tests {
    use super::parse_steps;

    #[test]
    fn transforms_steps_like_the_typescript_engine() {
        let cases: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../tests/fixtures/steps.json")).expect("fixture");
        for case in &cases {
            let source = case["source"].as_str().expect("source");
            assert_eq!(
                parse_steps(source),
                case["html"].as_str().expect("html"),
                "{source:?}"
            );
        }
    }
}
