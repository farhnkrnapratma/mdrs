use serde_json::{Value, json};

use super::directives::DirectiveKind;
use super::{Analysis, DefineEntry, DirectiveNode, Position, Range, js_trim, len16};

const SYMBOL_MODULE: u8 = 2;
const SYMBOL_NAMESPACE: u8 = 3;
const SYMBOL_FIELD: u8 = 8;
const SYMBOL_VARIABLE: u8 = 13;
const SYMBOL_STRING: u8 = 15;

fn kind_of(node: &DirectiveNode) -> Option<DirectiveKind> {
    node.spec.map(|spec| spec.kind)
}

/// Every directive, parents before children.
pub(super) fn all_directives(analysis: &Analysis) -> Vec<&DirectiveNode> {
    fn visit<'a>(node: &'a DirectiveNode, nodes: &mut Vec<&'a DirectiveNode>) {
        nodes.push(node);
        for child in &node.children {
            visit(child, nodes);
        }
    }
    let mut nodes = Vec::new();
    for node in &analysis.directives {
        visit(node, &mut nodes);
    }
    nodes
}

/// The innermost directive whose body holds the line.
pub(super) fn enclosing_directive(analysis: &Analysis, line: u32) -> Option<&DirectiveNode> {
    let last = u32::try_from(analysis.lines.len()).unwrap_or(u32::MAX);
    all_directives(analysis).into_iter().rev().find(|node| {
        let end = node
            .close_line
            .unwrap_or(if kind_of(node) == Some(DirectiveKind::Embed) {
                node.line
            } else {
                last
            });
        line > node.line && line < end
    })
}

pub(super) fn directive_on_line(analysis: &Analysis, line: u32) -> Option<&DirectiveNode> {
    all_directives(analysis)
        .into_iter()
        .find(|node| node.line == line)
}

pub(super) fn define_entry<'a>(analysis: &'a Analysis, name: &str) -> Option<&'a DefineEntry> {
    analysis
        .define
        .as_ref()?
        .entries
        .iter()
        .find(|entry| entry.name == name)
}

/// The variable named at the position, in a use or in its `:::define` entry.
pub(super) fn variable_at(analysis: &Analysis, position: Position) -> Option<&str> {
    analysis
        .variable_refs
        .iter()
        .find(|item| item.range.contains(position))
        .map(|item| item.name.as_str())
        .or_else(|| {
            analysis
                .define
                .as_ref()?
                .entries
                .iter()
                .find(|entry| entry.key_range.contains(position))
                .map(|entry| entry.name.as_str())
        })
}

pub(super) fn is_inside_define(analysis: &Analysis, line: u32) -> bool {
    analysis.define.as_ref().is_some_and(|define| {
        line > define.open_line && define.close_line.is_none_or(|close| line < close)
    })
}

pub(super) fn is_inside_fence(analysis: &Analysis, line: u32) -> bool {
    analysis
        .fences
        .iter()
        .any(|fence| line > fence.start && line < fence.end)
}

fn line_range(analysis: &Analysis, start: u32, end: u32) -> Range {
    Range {
        start: Position {
            line: start,
            character: 0,
        },
        end: Position {
            line: end,
            character: analysis
                .lines
                .get(end as usize)
                .map_or(0, |line| len16(line)),
        },
    }
}

fn directive_symbol(analysis: &Analysis, node: &DirectiveNode) -> Value {
    let label = node.attributes.iter().find(|attribute| {
        matches!(
            attribute.name.as_str(),
            "title" | "summary" | "label" | "key" | "url"
        )
    });
    let tab = kind_of(node) == Some(DirectiveKind::Tab);
    let name = format!(
        "{}{}{}",
        if tab { "::" } else { ":::" },
        node.name,
        label.map_or_else(String::new, |label| format!(" {}", label.value))
    );
    json!({
        "name": name,
        "kind": if tab { SYMBOL_FIELD } else { SYMBOL_MODULE },
        "range": line_range(analysis, node.line, node.close_line.unwrap_or(node.line)),
        "selectionRange": node.name_range,
        "children": node.children.iter().map(|child| directive_symbol(analysis, child)).collect::<Vec<_>>(),
    })
}

/// The heading after `index` that ends its section, if any.
fn section_end(analysis: &Analysis, index: usize) -> Option<u32> {
    let level = analysis.headings[index].level;
    analysis.headings[index + 1..]
        .iter()
        .find(|item| item.level <= level)
        .map(|item| item.line)
}

/// The outline: `:::define`, headings as sections, and the directives inside them.
#[must_use]
pub fn document_symbols(analysis: &Analysis) -> Vec<Value> {
    let mut roots: Vec<usize> = Vec::new();
    let mut arena: Vec<(Value, Vec<usize>)> = Vec::new();
    let last = u32::try_from(analysis.lines.len().saturating_sub(1)).unwrap_or(u32::MAX);

    if let Some(define) = &analysis.define {
        let end = define.close_line.unwrap_or(define.open_line);
        let children: Vec<Value> = define
            .entries
            .iter()
            .map(|entry| {
                json!({
                    "name": entry.name,
                    "detail": entry.value_text,
                    "kind": SYMBOL_VARIABLE,
                    "range": Range { start: entry.key_range.start, end: entry.value_range.end },
                    "selectionRange": entry.key_range,
                })
            })
            .collect();
        arena.push((
            json!({
                "name": ":::define",
                "kind": SYMBOL_NAMESPACE,
                "range": line_range(analysis, define.open_line, end),
                "selectionRange": line_range(analysis, define.open_line, define.open_line),
                "children": children,
            }),
            Vec::new(),
        ));
        roots.push(0);
    }

    enum Item<'a> {
        Heading(usize),
        Directive(&'a DirectiveNode),
    }
    let mut items: Vec<(u32, Item<'_>)> = analysis
        .headings
        .iter()
        .enumerate()
        .map(|(index, heading)| (heading.line, Item::Heading(index)))
        .chain(
            analysis
                .directives
                .iter()
                .map(|node| (node.line, Item::Directive(node))),
        )
        .collect();
    items.sort_by_key(|(line, _)| *line);

    let mut stack: Vec<(u32, usize, u32)> = Vec::new();
    for (line, item) in items {
        while stack.last().is_some_and(|&(_, _, end)| end < line) {
            stack.pop();
        }
        let symbol = match item {
            Item::Heading(index) => {
                // A section ends before the next heading of its level or higher, so the end
                // check above already closed every section this heading would.
                let heading = &analysis.headings[index];
                let end = section_end(analysis, index)
                    .map_or(last, |next| next.saturating_sub(1).max(heading.line));
                let name = if heading.text.is_empty() {
                    "#".repeat(heading.level as usize)
                } else {
                    heading.text.clone()
                };
                let id = arena.len();
                arena.push((
                    json!({
                        "name": name,
                        "kind": SYMBOL_STRING,
                        "range": line_range(analysis, heading.line, end),
                        "selectionRange": heading.range,
                        "children": [],
                    }),
                    Vec::new(),
                ));
                if let Some(&(_, parent, _)) = stack.last() {
                    arena[parent].1.push(id);
                } else {
                    roots.push(id);
                }
                stack.push((heading.level, id, end));
                continue;
            }
            Item::Directive(node) => directive_symbol(analysis, node),
        };
        let id = arena.len();
        arena.push((symbol, Vec::new()));
        if let Some(&(_, parent, _)) = stack.last() {
            arena[parent].1.push(id);
        } else {
            roots.push(id);
        }
    }

    fn build(arena: &[(Value, Vec<usize>)], id: usize) -> Value {
        let (symbol, children) = &arena[id];
        let mut symbol = symbol.clone();
        if !children.is_empty()
            && let Some(Value::Array(list)) = symbol.get_mut("children")
        {
            list.extend(children.iter().map(|&child| build(arena, child)));
        }
        symbol
    }
    roots.iter().map(|&root| build(&arena, root)).collect()
}

/// The foldable regions: frontmatter, `:::define`, directives, branches, fences and sections.
#[must_use]
pub fn folding_ranges(analysis: &Analysis) -> Vec<Value> {
    let mut ranges = Vec::new();
    let mut add = |start: u32, end: Option<u32>, region: bool| {
        if let Some(end) = end.filter(|&end| end > start) {
            ranges.push(if region {
                json!({ "startLine": start, "endLine": end, "kind": "region" })
            } else {
                json!({ "startLine": start, "endLine": end })
            });
        }
    };
    if let Some(frontmatter) = analysis.frontmatter {
        add(frontmatter.start, Some(frontmatter.end), true);
    }
    if let Some(define) = &analysis.define {
        add(define.open_line, define.close_line, true);
    }
    for node in all_directives(analysis) {
        add(node.line, node.close_line, false);
    }
    for block in &analysis.conditionals {
        let branches: Vec<u32> = block
            .lines
            .iter()
            .copied()
            .chain(block.close_line)
            .collect();
        for pair in branches.windows(2) {
            add(pair[0], Some(pair[1].saturating_sub(1)), false);
        }
    }
    for fence in &analysis.fences {
        add(fence.start, Some(fence.end), false);
    }
    let last = u32::try_from(analysis.lines.len().saturating_sub(1)).unwrap_or(u32::MAX);
    for (index, heading) in analysis.headings.iter().enumerate() {
        let mut end = section_end(analysis, index).map_or(last, |next| next.saturating_sub(1));
        while end > heading.line && js_trim(&analysis.lines[end as usize]).is_empty() {
            end -= 1;
        }
        add(heading.line, Some(end), false);
    }
    ranges
}

fn location(uri: &str, range: Range) -> Value {
    json!({ "uri": uri, "range": range })
}

/// Where the variable at the position is defined.
#[must_use]
pub fn definition(analysis: &Analysis, uri: &str, position: Position) -> Option<Value> {
    let entry = define_entry(analysis, variable_at(analysis, position)?)?;
    Some(location(uri, entry.key_range))
}

/// Every use of the variable at the position, and its definition when asked.
#[must_use]
pub fn references(
    analysis: &Analysis,
    uri: &str,
    position: Position,
    include_declaration: bool,
) -> Vec<Value> {
    let Some(name) = variable_at(analysis, position) else {
        return Vec::new();
    };
    let entry = define_entry(analysis, name).filter(|_| include_declaration);
    entry
        .map(|entry| location(uri, entry.key_range))
        .into_iter()
        .chain(
            analysis
                .variable_refs
                .iter()
                .filter(|item| item.name == name)
                .map(|item| location(uri, item.range)),
        )
        .collect()
}

/// The ranges of the variable at the position: its definition and every use.
#[must_use]
pub fn document_highlights(analysis: &Analysis, position: Position) -> Vec<Range> {
    let Some(name) = variable_at(analysis, position) else {
        return Vec::new();
    };
    let ranges: Vec<Range> = analysis
        .variable_refs
        .iter()
        .filter(|item| item.name == name)
        .map(|item| item.range)
        .collect();
    match define_entry(analysis, name) {
        Some(entry)
            if !ranges
                .iter()
                .any(|item| item.contains(entry.key_range.start)) =>
        {
            std::iter::once(entry.key_range).chain(ranges).collect()
        }
        _ => ranges,
    }
}
