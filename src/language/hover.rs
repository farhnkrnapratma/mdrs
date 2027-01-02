use serde_json::{Value, json};

use super::directives::{DirectiveKind, DirectiveSpec, directive_spec, keyword_docs};
use super::scan::conditional_keyword;
use super::structure::{define_entry, directive_on_line, variable_at};
use super::{Analysis, Position, Range};

/// The hover text of a directive.
#[must_use]
pub fn directive_markdown(spec: &DirectiveSpec) -> String {
    let prefix = if spec.kind == DirectiveKind::Tab {
        "::"
    } else {
        ":::"
    };
    let mut parts = vec![format!("**{prefix}{}**", spec.name), spec.summary.clone()];
    if !spec.attributes.is_empty() {
        let mut table = vec![
            "| Attribute | Required | Description |".to_owned(),
            "| --- | --- | --- |".to_owned(),
        ];
        table.extend(spec.attributes.iter().map(|attribute| {
            format!(
                "| `{}` | {} | {} |",
                attribute.name,
                if attribute.required { "yes" } else { "no" },
                attribute.description
            )
        }));
        parts.push(table.join("\n"));
    }
    parts.push(format!("[Documentation]({})", spec.docs));
    parts.join("\n\n")
}

fn markdown(value: &str, range: Option<Range>) -> Value {
    let mut hover = json!({ "contents": { "kind": "markdown", "value": value } });
    if let Some(range) = range {
        hover["range"] = json!(range);
    }
    hover
}

fn is_word(unit: u16) -> bool {
    u8::try_from(unit)
        .is_ok_and(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

/// The `[\w-]` word around a UTF-16 column: its text, start and end.
fn word_at(text: &[u16], character: usize) -> Option<(String, usize, usize)> {
    let mut start = character.min(text.len());
    let mut end = start;
    while start > 0 && is_word(text[start - 1]) {
        start -= 1;
    }
    while end < text.len() && is_word(text[end]) {
        end += 1;
    }
    (start != end).then(|| (String::from_utf16_lossy(&text[start..end]), start, end))
}

/// The hover at a position.
#[must_use]
pub fn hover(analysis: &Analysis, position: Position) -> Option<Value> {
    let node = directive_on_line(analysis, position.line);
    if let Some(node) = node
        && let Some(spec) = node.spec
        && node.name_range.contains(position)
    {
        return Some(markdown(&directive_markdown(spec), Some(node.name_range)));
    }

    if let Some(node) = node
        && let Some(attribute) = node
            .attributes
            .iter()
            .find(|attribute| attribute.name_range.contains(position))
    {
        let spec = node.spec.and_then(|spec| {
            spec.attributes
                .iter()
                .find(|item| item.name == attribute.name)
        });
        let value = spec.map_or_else(
            || {
                format!(
                    "`{}` is not an attribute of :::{} and is ignored.",
                    attribute.name, node.name
                )
            },
            |spec| {
                format!(
                    "**{}** ({})\n\n{}",
                    spec.name,
                    if spec.required {
                        "required"
                    } else {
                        "optional"
                    },
                    spec.description
                )
            },
        );
        return Some(markdown(&value, Some(attribute.name_range)));
    }

    if let Some(name) = variable_at(analysis, position) {
        let value = define_entry(analysis, name).map_or_else(
            || format!("`{name}` is not defined in :::define."),
            |entry| {
                format!(
                    "```mdrs\n{}: {}\n```\n\nDefined in :::define on line {}.",
                    entry.name,
                    entry.value_text,
                    entry.key_range.start.line + 1
                )
            },
        );
        return Some(markdown(&value, None));
    }

    let line_text = analysis
        .lines
        .get(position.line as usize)
        .map_or("", String::as_str);
    let units: Vec<u16> = line_text.encode_utf16().collect();
    let (word, start, end) = word_at(&units, position.character as usize)?;
    if let Some(conditional) = conditional_keyword(line_text)
        && word == conditional
        && let Some(spec) = directive_spec(&word)
    {
        return Some(markdown(&directive_markdown(spec), None));
    }
    let before = String::from_utf16_lossy(&units[..start]);
    if let Some(docs) = keyword_docs(&word)
        && before.contains("${")
    {
        return Some(markdown(docs, None));
    }
    let next = units.get(end).copied();
    if word == "get" && next == Some(u16::from(b'(')) {
        return keyword_docs("get").map(|docs| markdown(docs, None));
    }
    if word == "this" && next == Some(u16::from(b'.')) {
        return keyword_docs("this").map(|docs| markdown(docs, None));
    }
    None
}
