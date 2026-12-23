use serde_json::{Value, json};

use super::directives::{DirectiveKind, DirectiveSpec, directive_spec, directives, keyword_docs};
use super::scan;
use super::structure::{enclosing_directive, is_inside_define, is_inside_fence};
use super::{Analysis, DefineEntry, Position, Range, is_js_space, js_trim, len16, slice16};

const KIND_FUNCTION: u8 = 3;
const KIND_VARIABLE: u8 = 6;
const KIND_MODULE: u8 = 9;
const KIND_PROPERTY: u8 = 10;
const KIND_KEYWORD: u8 = 14;
const KIND_CONSTANT: u8 = 21;
const SNIPPET: u8 = 2;

fn markdown(value: &str) -> Value {
    json!({ "kind": "markdown", "value": value })
}

fn documentation(spec: &DirectiveSpec) -> Value {
    let attributes = if spec.attributes.is_empty() {
        String::new()
    } else {
        let list: Vec<String> = spec
            .attributes
            .iter()
            .map(|attribute| {
                format!(
                    "`{}`{}",
                    attribute.name,
                    if attribute.required {
                        " (required)"
                    } else {
                        ""
                    }
                )
            })
            .collect();
        format!("\n\nAttributes: {}", list.join(", "))
    };
    markdown(&format!(
        "{}{attributes}\n\n[Documentation]({})",
        spec.summary, spec.docs
    ))
}

fn first_content_line(analysis: &Analysis) -> u32 {
    let mut line = analysis
        .frontmatter
        .map_or(0, |frontmatter| frontmatter.end + 1);
    while (line as usize) < analysis.lines.len()
        && js_trim(&analysis.lines[line as usize]).is_empty()
    {
        line += 1;
    }
    line
}

fn replace(position: Position, start: u32) -> Range {
    Range {
        start: Position {
            line: position.line,
            character: start,
        },
        end: position,
    }
}

fn directive_items(
    analysis: &Analysis,
    position: Position,
    typed: &str,
    start: u32,
    colons: &str,
) -> Vec<Value> {
    let first_content = first_content_line(analysis);
    let parent_is_group = enclosing_directive(analysis, position.line)
        .and_then(|parent| parent.spec)
        .is_some_and(|spec| spec.kind == DirectiveKind::TabGroup);
    let typed = typed.to_ascii_lowercase();
    directives()
        .iter()
        .filter(|spec| match spec.kind {
            DirectiveKind::Tab => false,
            DirectiveKind::Define => position.line == first_content && analysis.define.is_none(),
            DirectiveKind::Math | DirectiveKind::References | DirectiveKind::Verbatim => true,
            kind => !parent_is_group || kind == DirectiveKind::Conditional,
        })
        .map(|spec| {
            let conditional = spec.kind == DirectiveKind::Conditional;
            let snippet = spec
                .snippet
                .strip_suffix(":::")
                .map_or_else(|| spec.snippet.to_owned(), |body| format!("{body}{colons}"));
            json!({
                "label": format!(":::{}", spec.name),
                "filterText": format!(":::{}", spec.name),
                "kind": if conditional { KIND_KEYWORD } else { KIND_MODULE },
                "detail": if conditional { "MDRS conditional" } else { "MDRS directive" },
                "documentation": documentation(spec),
                "insertTextFormat": SNIPPET,
                "textEdit": { "range": replace(position, start), "newText": format!("{colons}{snippet}") },
                "sortText": format!("{}{}", if conditional { '1' } else { '0' }, spec.name),
                "preselect": !typed.is_empty() && spec.name.starts_with(&typed),
            })
        })
        .collect()
}

fn attribute_items(name: &str, present: &str, position: Position, typed: &str) -> Vec<Value> {
    let used = scan::used_attributes(present);
    let Some(spec) = directive_spec(name) else {
        return Vec::new();
    };
    spec.attributes
        .iter()
        .filter(|attribute| !used.iter().any(|name| name == attribute.name))
        .map(|attribute| {
            json!({
                "label": attribute.name,
                "kind": KIND_PROPERTY,
                "detail": if attribute.required { "required" } else { "optional" },
                "documentation": markdown(attribute.description),
                "insertTextFormat": SNIPPET,
                "textEdit": {
                    "range": replace(position, position.character.saturating_sub(len16(typed))),
                    "newText": format!("{}=\"$1\"", attribute.name),
                },
                "sortText": format!("{}{}", if attribute.required { '0' } else { '1' }, attribute.name),
            })
        })
        .collect()
}

/// The text after the last unclosed `${`, if the cursor is inside one.
fn open_interpolation(before: &str) -> Option<&str> {
    let mut search = before.len();
    while let Some(index) = before[..search].rfind("${") {
        let backslashes = before[..index]
            .bytes()
            .rev()
            .take_while(|&byte| byte == b'\\')
            .count();
        if backslashes % 2 == 0 {
            let inner = &before[index + 2..];
            let mut depth = 0;
            let mut quote = None;
            for ch in inner.chars() {
                match quote {
                    Some(open) => {
                        if ch == open {
                            quote = None;
                        }
                    }
                    None if ch == '"' || ch == '\'' => quote = Some(ch),
                    None if ch == '{' => depth += 1,
                    None if ch == '}' => {
                        if depth == 0 {
                            return None;
                        }
                        depth -= 1;
                    }
                    None => {}
                }
            }
            return Some(inner);
        }
        // Like `lastIndexOf('${', index - 1)`: the next match starts before `index`.
        search = index + 1;
    }
    None
}

fn inside_string(source: &str) -> bool {
    let mut quote = None;
    let mut chars = source.chars();
    while let Some(ch) = chars.next() {
        match quote {
            Some(open) => {
                if ch == '\\' {
                    chars.next();
                } else if ch == open {
                    quote = None;
                }
            }
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None => {}
        }
    }
    quote.is_some()
}

/// The identifier the cursor is in, like `/[A-Za-z_]\w*$/`.
fn trailing_word(expression: &str) -> &str {
    let bytes = expression.as_bytes();
    let mut start = bytes.len();
    while start > 0 && (bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_') {
        start -= 1;
    }
    while start < bytes.len() && bytes[start].is_ascii_digit() {
        start += 1;
    }
    &expression[start..]
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Body,
    Define,
    Condition,
}

fn variable(name: &str, value_text: &str, range: Range) -> Value {
    json!({
        "label": name,
        "kind": KIND_VARIABLE,
        "detail": value_text,
        "textEdit": { "range": range, "newText": name },
        "sortText": format!("0{name}"),
    })
}

fn expression_items(
    analysis: &Analysis,
    position: Position,
    expression: &str,
    mode: Mode,
) -> Vec<Value> {
    if inside_string(expression) {
        return Vec::new();
    }
    let word = trailing_word(expression);
    let before_word = expression[..expression.len() - word.len()].trim_end_matches(is_js_space);
    let range = replace(position, position.character.saturating_sub(len16(word)));
    let all: &[DefineEntry] = analysis
        .define
        .as_ref()
        .map_or(&[], |define| &define.entries);
    let entries: Vec<&DefineEntry> = if mode == Mode::Define {
        let before: Vec<&DefineEntry> = all
            .iter()
            .filter(|entry| {
                entry.key_range.start.line < position.line
                    || (entry.key_range.start.line == position.line
                        && entry.key_range.end.character <= position.character)
            })
            .collect();
        before[..before.len().saturating_sub(1)].to_vec()
    } else {
        all.iter().collect()
    };

    if before_word.ends_with("this.") {
        return if mode == Mode::Define {
            entries
                .iter()
                .map(|entry| variable(&entry.name, &entry.value_text, range))
                .collect()
        } else {
            Vec::new()
        };
    }
    if before_word.ends_with('.') {
        return Vec::new();
    }

    let mut items = Vec::new();
    if mode == Mode::Define {
        for entry in &entries {
            let label = format!("this.{}", entry.name);
            let mut item = variable(&label, &entry.value_text, range);
            item["filterText"] = json!(label);
            items.push(item);
        }
        items.push(json!({
            "label": "this",
            "kind": KIND_KEYWORD,
            "documentation": keyword_docs("this"),
            "textEdit": { "range": range, "newText": "this." },
            "sortText": "1this",
        }));
    } else if mode == Mode::Body || analysis.define.is_some() {
        items.extend(
            entries
                .iter()
                .map(|entry| variable(&entry.name, &entry.value_text, range)),
        );
    }
    if mode == Mode::Body && before_word.is_empty() {
        for keyword in ["if", "elif", "else", "endif"] {
            let new_text = if keyword == "if" || keyword == "elif" {
                format!("{keyword} $1")
            } else {
                keyword.to_owned()
            };
            items.push(json!({
                "label": keyword,
                "kind": KIND_KEYWORD,
                "documentation": markdown(keyword_docs(keyword).unwrap_or_default()),
                "insertTextFormat": SNIPPET,
                "textEdit": { "range": range, "newText": new_text },
                "sortText": format!("2{keyword}"),
            }));
        }
    }
    items.push(json!({
        "label": "get",
        "kind": KIND_FUNCTION,
        "detail": "get(url, path)",
        "documentation": markdown(keyword_docs("get").unwrap_or_default()),
        "insertTextFormat": SNIPPET,
        "textEdit": { "range": range, "newText": "get('${1:https://}', '${2:.field}')" },
        "sortText": "3get",
    }));
    for literal in ["true", "false", "null"] {
        items.push(json!({
            "label": literal,
            "kind": KIND_CONSTANT,
            "textEdit": { "range": range, "newText": literal },
            "sortText": format!("4{literal}"),
        }));
    }
    items
}

/// The completions at a position.
#[must_use]
pub fn complete(analysis: &Analysis, position: Position) -> Vec<Value> {
    let line_text = analysis
        .lines
        .get(position.line as usize)
        .map_or("", String::as_str);
    let before = slice16(line_text, 0, position.character);
    if is_inside_fence(analysis, position.line)
        || analysis
            .frontmatter
            .is_some_and(|frontmatter| position.line <= frontmatter.end)
    {
        return Vec::new();
    }

    if is_inside_define(analysis, position.line) {
        let value = match scan::define_value(&before) {
            Some(value) => value,
            None if scan::define_key_only(&before) => return Vec::new(),
            None => &before,
        };
        return expression_items(
            analysis,
            position,
            scan::after_last_key(value),
            Mode::Define,
        );
    }

    if let Some((prefix, colons, typed)) = scan::directive_name(&before) {
        return directive_items(analysis, position, typed, len16(&before[..prefix]), colons);
    }

    if let Some(prefix) = scan::tab_name(&before)
        && enclosing_directive(analysis, position.line)
            .and_then(|parent| parent.spec)
            .is_some_and(|spec| spec.kind == DirectiveKind::TabGroup)
        && let Some(spec) = directive_spec("tab")
    {
        return vec![json!({
            "label": "::tab",
            "kind": KIND_MODULE,
            "documentation": documentation(spec),
            "insertTextFormat": SNIPPET,
            "textEdit": {
                "range": replace(position, len16(&before[..prefix])),
                "newText": format!("::{}", spec.snippet),
            },
        })];
    }

    if let Some(condition) = scan::condition(&before) {
        return expression_items(analysis, position, condition, Mode::Condition);
    }

    if let Some(inner) = open_interpolation(&before) {
        return expression_items(analysis, position, inner, Mode::Body);
    }

    if let Some(open) = scan::open_attribute_line(&before)
        && !inside_string(&before)
    {
        if open.colons == 2 && !open.name.eq_ignore_ascii_case("tab") {
            return Vec::new();
        }
        return attribute_items(open.name, open.present, position, open.typed);
    }
    Vec::new()
}
