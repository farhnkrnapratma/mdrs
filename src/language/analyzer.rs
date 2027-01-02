use std::collections::HashSet;

use url::Url;

use super::directives::{DirectiveKind, DirectiveSpec, directive_spec};
use super::scan;
use super::{
    Analysis, AttributeNode, ConditionalBlock, DefineBlock, DefineEntry, Diagnostic, DirectiveNode,
    Heading, LineSpan, Position, Range, Severity, VariableRef, col, is_js_space, js_trim, len16,
};
use crate::define::{Expr, Kind, Parser, Part, Token, is_valid_identifier, tokenize};

/// How deep directives and `:::if` blocks nest.
pub const MAX_DEPTH: usize = 16;
/// How deep `${if}` conditionals nest.
pub const MAX_INLINE_DEPTH: usize = 8;

const SOURCE: &str = "mdrs";

fn u32_of(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

fn is_blank(ch: char) -> bool {
    ch == ' ' || ch == '\t'
}

/// Splits like JavaScript's `text.split(/\r?\n/)`.
pub(super) fn split_lines(text: &str) -> Vec<String> {
    let pieces: Vec<&str> = text.split('\n').collect();
    let last = pieces.len() - 1;
    pieces
        .iter()
        .enumerate()
        .map(|(index, piece)| {
            if index < last {
                piece.strip_suffix('\r').unwrap_or(piece)
            } else {
                piece
            }
            .to_owned()
        })
        .collect()
}

fn heading_text(rest: &str) -> String {
    let chars: Vec<char> = rest.chars().collect();
    let mut end = chars.len();
    while end > 0 && is_blank(chars[end - 1]) {
        end -= 1;
    }
    let mut hashes = end;
    while hashes > 0 && chars[hashes - 1] == '#' {
        hashes -= 1;
    }
    if hashes < end && (hashes == 0 || is_blank(chars[hashes - 1])) {
        end = hashes;
        while end > 0 && is_blank(chars[end - 1]) {
            end -= 1;
        }
    }
    chars[..end].iter().collect()
}

const BACKTICK: u16 = b'`' as u16;
const SPACE: u16 = b' ' as u16;

/// Blanks code spans like `text.replace(/(`+)[\s\S]*?\1/g, …)`, backtracking included.
fn mask_code_spans(text: &[u16]) -> Vec<u16> {
    let mut out = text.to_vec();
    let mut index = 0;
    while index < text.len() {
        if text[index] != BACKTICK {
            index += 1;
            continue;
        }
        let run = text[index..]
            .iter()
            .take_while(|&&unit| unit == BACKTICK)
            .count();
        let end = (1..=run).rev().find_map(|size| {
            (index + size..=text.len().saturating_sub(size))
                .find(|&at| text[at..at + size].iter().all(|&unit| unit == BACKTICK))
                .map(|at| at + size)
        });
        if let Some(end) = end {
            out[index..end].fill(SPACE);
            index = end;
        } else {
            index += 1;
        }
    }
    out
}

fn skip_quoted(text: &[u16], start: usize) -> usize {
    let quote = text[start];
    let mut index = start + 1;
    while index < text.len() && text[index] != quote {
        index += if text[index] == u16::from(b'\\') {
            2
        } else {
            1
        };
    }
    index
}

fn find_expression_end(text: &[u16], open: usize) -> Option<usize> {
    let mut depth = 0i32;
    let mut index = open;
    while index < text.len() {
        let unit = text[index];
        if unit == u16::from(b'"') || unit == u16::from(b'\'') {
            index = skip_quoted(text, index) + 1;
            continue;
        }
        if unit == u16::from(b'{') {
            depth += 1;
        } else if unit == u16::from(b'}') {
            depth -= 1;
            if depth == 0 {
                return Some(index);
            }
        }
        index += 1;
    }
    None
}

fn find16(text: &[u16], needle: &[u16], from: usize) -> Option<usize> {
    (from..=text.len().saturating_sub(needle.len())).find(|&at| text[at..].starts_with(needle))
}

fn unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\'
            && let Some(&next) = chars.peek()
            && (next == '"' || next == '\\')
        {
            out.push(next);
            chars.next();
        } else {
            out.push(ch);
        }
    }
    out
}

fn walk(expr: &Expr, visit: &mut dyn FnMut(&Expr)) {
    visit(expr);
    match expr {
        Expr::Get { url, path } => {
            walk(url, visit);
            walk(path, visit);
        }
        Expr::Array(items) => items.iter().for_each(|item| walk(item, visit)),
        Expr::Object(entries) => entries.iter().for_each(|(_, value)| walk(value, visit)),
        Expr::Not(operand) | Expr::Negate(operand) => walk(operand, visit),
        Expr::Binary { left, right, .. } => {
            walk(left, visit);
            walk(right, visit);
        }
        Expr::Ternary {
            test,
            consequent,
            alternate,
        } => {
            walk(test, visit);
            walk(consequent, visit);
            walk(alternate, visit);
        }
        Expr::Template(parts) => {
            for part in parts {
                if let Part::Expression(inner) = part {
                    walk(inner, visit);
                }
            }
        }
        Expr::Number(_) | Expr::Str(_) | Expr::Bool(_) | Expr::Reference { .. } => {}
    }
}

/// Why a `get()` URL is rejected, if it is.
#[must_use]
pub fn url_problem(value: &str) -> Option<String> {
    let Ok(url) = Url::parse(value) else {
        return Some(format!("get() needs an absolute URL, got '{value}'."));
    };
    if url.scheme() != "https" {
        return Some("get() only fetches https:// URLs.".to_owned());
    }
    if !url.username().is_empty() || url.password().is_some_and(|password| !password.is_empty()) {
        return Some("get() URLs cannot carry a username or password.".to_owned());
    }
    None
}

/// Why a `get()` path is rejected, if it is.
#[must_use]
pub fn path_problem(value: &str) -> Option<String> {
    let Some(rest) = value.strip_prefix('.').filter(|rest| !rest.is_empty()) else {
        return Some(format!(
            "get() paths start with a dot and name a field, such as '.name' (got '{value}')."
        ));
    };
    (!scan::is_jq_path(rest)).then(|| {
        format!("'{value}' is not a valid jq-style path. Use .name, .items[0] or .[\"odd-key\"].")
    })
}

/// The inline keyword at the start of `${…}`: the leading space, the word and the rest.
fn inline_keyword(inner: &str) -> Option<(&str, &'static str, &str)> {
    let start = inner.find(|ch| !is_js_space(ch)).unwrap_or(inner.len());
    let after = &inner[start..];
    ["if", "elif", "else", "endif"]
        .into_iter()
        .find_map(|word| {
            let rest = after.strip_prefix(word)?;
            let boundary = rest
                .chars()
                .next()
                .is_none_or(|ch| !(ch.is_ascii_alphanumeric() || ch == '_'));
            boundary.then_some((&inner[..start], word, rest))
        })
}

struct Node {
    name: String,
    spec: Option<&'static DirectiveSpec>,
    line: u32,
    colons: u32,
    name_range: Range,
    attributes: Vec<AttributeNode>,
    close_line: Option<u32>,
    children: Vec<usize>,
}

impl Node {
    fn kind(&self) -> Option<DirectiveKind> {
        self.spec.map(|spec| spec.kind)
    }
}

struct InlineOpen {
    range: Range,
    saw_else: bool,
    text: String,
}

struct BlockOpen {
    block: usize,
    saw_else: bool,
    text: String,
}

struct State {
    lines: Vec<String>,
    diagnostics: Vec<Diagnostic>,
    define: Option<DefineBlock>,
    conditionals: Vec<ConditionalBlock>,
    headings: Vec<Heading>,
    fences: Vec<LineSpan>,
    variable_refs: Vec<VariableRef>,
    nodes: Vec<Node>,
    roots: Vec<usize>,
    stack: Vec<usize>,
    defined: HashSet<String>,
    has_define: bool,
    inline: Vec<InlineOpen>,
    blocks: Vec<BlockOpen>,
}

/// Analyzes a document for diagnostics and the structure editors navigate.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn analyze(text: &str) -> Analysis {
    let lines = split_lines(text);
    let mut state = State {
        lines,
        diagnostics: Vec::new(),
        define: None,
        conditionals: Vec::new(),
        headings: Vec::new(),
        fences: Vec::new(),
        variable_refs: Vec::new(),
        nodes: Vec::new(),
        roots: Vec::new(),
        stack: Vec::new(),
        defined: HashSet::new(),
        has_define: false,
        inline: Vec::new(),
        blocks: Vec::new(),
    };

    let mut frontmatter = None;
    let mut body = 0;
    let fence_of = |line: &str, marks: &[&str]| {
        marks.iter().any(|mark| {
            line.strip_prefix(mark)
                .is_some_and(|rest| rest.bytes().all(|byte| byte == b' ' || byte == b'\t'))
        })
    };
    if fence_of(&state.lines[0], &["---"])
        && let Some(end) =
            (1..state.lines.len()).find(|&index| fence_of(&state.lines[index], &["---", "..."]))
    {
        frontmatter = Some(LineSpan {
            start: 0,
            end: u32_of(end),
        });
        let yaml = state.lines[1..end].join("\n");
        state.check_frontmatter(&yaml);
        body = end + 1;
    }
    let mut first_content = body;
    while first_content < state.lines.len() && js_trim(&state.lines[first_content]).is_empty() {
        first_content += 1;
    }
    state.has_define = state
        .lines
        .get(first_content)
        .and_then(|line| scan::open_line(line))
        .is_some_and(|open| open.name.eq_ignore_ascii_case("define") && open.prefix.is_empty());

    let mut fence: Option<(char, usize, u32)> = None;
    let mut literal: Option<(usize, u32)> = None;
    let mut math: Option<usize> = None;
    let mut references = 0;

    for index in body..state.lines.len() {
        let source = state.lines[index].clone();
        let line = u32_of(index);

        if let Some((marker, length, start)) = fence {
            if let Some((close, info)) = scan::fence_line(&source)
                && close.starts_with(marker)
                && close.len() >= length
                && js_trim(info).is_empty()
            {
                state.fences.push(LineSpan { start, end: line });
                fence = None;
            }
            continue;
        }

        if let Some((colons, _)) = literal {
            if let Some((prefix, close)) = scan::close_line(&source)
                && prefix == 0
                && close == colons
            {
                literal = None;
            }
            continue;
        }

        if let Some(define) = state
            .define
            .as_mut()
            .filter(|define| define.close_line.is_none())
        {
            if scan::close_line(&source).is_some_and(|(_, colons)| colons == 3) {
                define.close_line = Some(line);
                let open = define.open_line;
                let entries = state.check_define_block(open, line);
                if let Some(define) = state.define.as_mut() {
                    define.entries = entries;
                }
            }
            continue;
        }

        if let Some(node) = math {
            if scan::close_line(&source).is_some_and(|(_, colons)| colons >= 3) {
                state.nodes[node].close_line = Some(line);
                state.stack.pop();
                math = None;
            } else {
                state.scan_interpolations(&source, line);
            }
            continue;
        }

        if let Some((open, info)) = scan::fence_line(&source)
            && !(open.starts_with('`') && info.contains('`'))
        {
            let marker = open.chars().next().unwrap_or('`');
            fence = Some((marker, open.len(), line));
            continue;
        }

        if let Some(open) = scan::open_line(&source) {
            let scan::Open {
                prefix,
                colons,
                name: raw_name,
                rest,
            } = open;
            let name = raw_name.to_ascii_lowercase();
            let name_start = u32_of(prefix.len() + colons.len());
            let name_end = name_start + u32_of(raw_name.len());
            let name_range = Range::line(line, u32_of(prefix.len()), name_end);
            let spec = directive_spec(&name);

            if name == "define" {
                if index == first_content && prefix.is_empty() && state.define.is_none() {
                    state.define = Some(DefineBlock {
                        open_line: line,
                        close_line: None,
                        entries: Vec::new(),
                    });
                    continue;
                }
                state.report(
                    name_range,
                    "Only one :::define block is allowed, and it must be the first thing in the document.",
                    Severity::Error,
                );
                continue;
            }

            if spec.is_some_and(|spec| spec.kind == DirectiveKind::Conditional) {
                if prefix.contains('>') {
                    state.report(
                        name_range,
                        format!(":::{name} inside a blockquote is plain text; put the conditional around the whole blockquote."),
                        Severity::Warning,
                    );
                    continue;
                }
                state.handle_conditional(&name, rest, line, name_end, name_range);
                continue;
            }

            if name == "literal" {
                if !js_trim(rest).is_empty() {
                    state.report(
                        name_range,
                        ":::literal takes no attributes.",
                        Severity::Warning,
                    );
                }
                literal = Some((colons.len(), line));
                continue;
            }

            let attributes = state.parse_attributes(rest, line, name_end);
            state.scan_interpolations(&source, line);
            let node = Node {
                name,
                spec,
                line,
                colons: u32_of(colons.len()),
                name_range,
                attributes,
                close_line: None,
                children: Vec::new(),
            };

            if let Some(spec) = spec {
                state.check_attributes(&node);
                match spec.kind {
                    DirectiveKind::Tab => {
                        state.report(
                            name_range,
                            "::tab takes two colons and must sit inside :::tabs or :::snippets.",
                            Severity::Error,
                        );
                        continue;
                    }
                    DirectiveKind::Embed => {
                        state.check_embed(&node);
                        state.attach(node);
                        continue;
                    }
                    DirectiveKind::References => {
                        references += 1;
                        if references > 1 {
                            state.report(
                                name_range,
                                "Use at most one :::references block per document.",
                                Severity::Error,
                            );
                        }
                        if !js_trim(rest).is_empty() {
                            state.report(
                                name_range,
                                "The opening line is exactly :::references, without attributes.",
                                Severity::Error,
                            );
                        }
                    }
                    _ => {}
                }
            } else {
                state.report(
                    name_range,
                    format!("Unknown directive ':::{raw_name}'. It renders as plain text."),
                    Severity::Warning,
                );
            }

            if state.stack.len() >= MAX_DEPTH {
                state.report(
                    name_range,
                    format!(
                        "Directives nest at most {MAX_DEPTH} levels deep; this line is plain text."
                    ),
                    Severity::Warning,
                );
                continue;
            }
            let is_math = node.kind() == Some(DirectiveKind::Math);
            let id = state.attach(node);
            state.stack.push(id);
            if is_math {
                math = Some(id);
            }
            continue;
        }

        if let Some((prefix, raw_name, rest)) = scan::tab_line(&source)
            && raw_name.eq_ignore_ascii_case("tab")
        {
            let name_end = u32_of(prefix.len() + 2 + raw_name.len());
            let name_range = Range::line(line, u32_of(prefix.len()), name_end);
            let attributes = state.parse_attributes(rest, line, name_end);
            let node = Node {
                name: "tab".to_owned(),
                spec: directive_spec("tab"),
                line,
                colons: 2,
                name_range,
                attributes,
                close_line: None,
                children: Vec::new(),
            };
            let parent = state.stack.last().map(|&parent| &state.nodes[parent]);
            let Some(parent) =
                parent.filter(|parent| parent.kind() == Some(DirectiveKind::TabGroup))
            else {
                state.report(
                    name_range,
                    "::tab must sit directly inside :::tabs or :::snippets.",
                    Severity::Error,
                );
                continue;
            };
            if !node
                .attributes
                .iter()
                .any(|attribute| attribute.name == "label")
            {
                let message = format!("Every ::tab in :::{} requires label=\"...\"", parent.name);
                state.report(name_range, message, Severity::Error);
            }
            state.check_unknown_attributes(&node);
            state.scan_interpolations(&source, line);
            let id = state.attach(node);
            state.stack.push(id);
            continue;
        }

        if let Some((prefix, colons)) = scan::close_line(&source) {
            let start = u32_of(prefix);
            let close_range = Range::line(line, start, start + u32_of(colons));
            let top = state.stack.last().copied();
            let top_kind = top.and_then(|top| state.nodes[top].kind());
            if colons == 2 {
                if let (Some(top), Some(DirectiveKind::Tab)) = (top, top_kind) {
                    state.nodes[top].close_line = Some(line);
                    state.stack.pop();
                } else {
                    state.report(
                        close_range,
                        "`::` has no open ::tab to close. It renders as plain text.",
                        Severity::Warning,
                    );
                }
                continue;
            }
            let Some(top) = top else {
                state.report(
                    close_range,
                    "`:::` has no open block to close. It renders as plain text.",
                    Severity::Warning,
                );
                continue;
            };
            if top_kind == Some(DirectiveKind::Tab) {
                let range = state.nodes[top].name_range;
                state.report(range, "::tab is never closed with `::`.", Severity::Error);
                state.stack.pop();
                // A ::tab only opens inside its group, so the group is next on the stack.
                if let Some(&group) = state.stack.last() {
                    state.close_node(group, line);
                }
                continue;
            }
            state.close_node(top, line);
            continue;
        }

        if let Some((level, whole)) = scan::heading_line(&source) {
            state.headings.push(Heading {
                level: u32_of(level),
                text: heading_text(&source[whole..]),
                line,
                range: Range::line(line, 0, len16(&source)),
            });
        }
        state.scan_interpolations(&source, line);
    }

    state.finish(literal);
    let directives = state
        .roots
        .iter()
        .map(|&root| build(&state.nodes, root))
        .collect();
    Analysis {
        lines: state.lines,
        frontmatter,
        define: state.define,
        directives,
        conditionals: state.conditionals,
        headings: state.headings,
        fences: state.fences,
        variable_refs: state.variable_refs,
        diagnostics: state.diagnostics,
    }
}

fn build(nodes: &[Node], id: usize) -> DirectiveNode {
    let node = &nodes[id];
    DirectiveNode {
        name: node.name.clone(),
        spec: node.spec,
        line: node.line,
        colons: node.colons,
        name_range: node.name_range,
        attributes: node.attributes.clone(),
        close_line: node.close_line,
        children: node
            .children
            .iter()
            .map(|&child| build(nodes, child))
            .collect(),
    }
}

fn token_end(source: &[u16], token: &Token) -> usize {
    let quote = source.get(token.pos).copied();
    if token.kind == Kind::Str
        && (quote == Some(u16::from(b'"')) || quote == Some(u16::from(b'\'')))
    {
        let quote = quote.unwrap_or_default();
        let mut index = token.pos + 1;
        while index < source.len() && source[index] != quote {
            index += if source[index] == u16::from(b'\\') {
                2
            } else {
                1
            };
        }
        return (index + 1).min(source.len());
    }
    token.pos + (len16(&token.value) as usize).max(1)
}

impl State {
    fn report(&mut self, range: Range, message: impl Into<String>, severity: Severity) {
        self.diagnostics.push(Diagnostic {
            range,
            message: message.into(),
            severity,
            source: SOURCE,
        });
    }

    fn line_range(&self, line: u32) -> Range {
        Range::line(line, 0, len16(&self.lines[line as usize]))
    }

    fn attach(&mut self, node: Node) -> usize {
        let id = self.nodes.len();
        self.nodes.push(node);
        if let Some(&parent) = self.stack.last() {
            self.nodes[parent].children.push(id);
        } else {
            self.roots.push(id);
        }
        id
    }

    fn close_node(&mut self, id: usize, line: u32) {
        self.nodes[id].close_line = Some(line);
        self.stack.pop();
        let node = &self.nodes[id];
        if node.kind() == Some(DirectiveKind::TabGroup)
            && !node
                .children
                .iter()
                .any(|&child| self.nodes[child].kind() == Some(DirectiveKind::Tab))
        {
            let message = format!(":::{} requires at least one ::tab", node.name);
            self.report(node.name_range, message, Severity::Error);
        }
    }

    fn finish(&mut self, literal: Option<(usize, u32)>) {
        if let Some(define) = &self.define
            && define.close_line.is_none()
        {
            let range = self.line_range(define.open_line);
            self.report(
                range,
                ":::define is never closed with `:::`.",
                Severity::Error,
            );
        }
        if let Some((colons, line)) = literal {
            let range = self.line_range(line);
            let message = format!(":::literal is never closed with {}.", ":".repeat(colons));
            self.report(range, message, Severity::Error);
        }
        for id in std::mem::take(&mut self.stack) {
            let node = &self.nodes[id];
            let closer = if node.kind() == Some(DirectiveKind::Tab) {
                " with `::`"
            } else {
                " with `:::`"
            };
            let message = format!(
                ":::{} is never closed{closer}. It renders as plain text from here on.",
                node.name
            );
            self.report(node.name_range, message, Severity::Error);
        }
        for open in std::mem::take(&mut self.blocks) {
            let range = self.line_range(self.conditionals[open.block].lines[0]);
            let message = format!("':::if {}' is never closed with :::endif", open.text);
            self.report(range, message, Severity::Error);
        }
        for open in std::mem::take(&mut self.inline) {
            let message = format!("'${{if {}}}' is never closed with ${{endif}}", open.text);
            self.report(open.range, message, Severity::Error);
        }
    }

    fn check_frontmatter(&mut self, yaml: &str) {
        let Some(error) = crate::frontmatter::yaml_error(yaml) else {
            return;
        };
        // Errors without a mark, such as a comment-only document, point at the first YAML line.
        let (reason, line, column) = scan::yaml_mark(&error)
            .map_or((error.as_str(), 1, 0), |(reason, line, column)| {
                (reason, line, column.saturating_sub(1))
            });
        let message = format!("Invalid frontmatter YAML: {reason}");
        self.report(
            Range::line(line, column, column + 1),
            message,
            Severity::Error,
        );
    }

    fn parse_attributes(&mut self, rest: &str, line: u32, offset: u32) -> Vec<AttributeNode> {
        let mut attributes = Vec::new();
        let mut leftover = rest.to_owned();
        for found in scan::attributes(rest) {
            let whole = &rest[found.start..found.end];
            let name = &rest[found.start..found.name_end];
            let value = &rest[found.value_start..found.value_end];
            let start = offset + col(rest, found.start);
            let value_start = start + len16(name) + 2;
            attributes.push(AttributeNode {
                name: name.to_ascii_lowercase(),
                value: unescape(value),
                name_range: Range::line(line, start, start + len16(name)),
                value_range: Range::line(line, value_start, value_start + len16(value)),
            });
            let blank = " ".repeat(len16(whole) as usize);
            leftover = leftover.replacen(whole, &blank, 1);
        }
        let mut stray_start = None;
        for (at, ch) in leftover.char_indices().chain([(leftover.len(), ' ')]) {
            match (stray_start, is_js_space(ch)) {
                (None, false) => stray_start = Some(at),
                (Some(from), true) => {
                    let word = &leftover[from..at];
                    let start = offset + col(&leftover, from);
                    self.report(
                        Range::line(line, start, start + len16(word)),
                        format!("'{word}' is not a key=\"value\" attribute and is ignored. Values need double quotes."),
                        Severity::Warning,
                    );
                    stray_start = None;
                }
                _ => {}
            }
        }
        attributes
    }

    fn check_unknown_attributes(&mut self, node: &Node) {
        let mut seen = HashSet::new();
        for attribute in &node.attributes {
            let known = node.spec.is_some_and(|spec| {
                spec.attributes
                    .iter()
                    .any(|item| item.name == attribute.name)
            });
            if !known {
                let message = format!(
                    ":::{} has no '{}' attribute; it is ignored.",
                    node.name, attribute.name
                );
                self.report(attribute.name_range, message, Severity::Warning);
            } else if seen.contains(&attribute.name) {
                let message = format!("'{}' is set more than once.", attribute.name);
                self.report(attribute.name_range, message, Severity::Warning);
            }
            seen.insert(attribute.name.clone());
        }
    }

    fn check_attributes(&mut self, node: &Node) {
        for spec in node.spec.map_or(&[][..], |spec| &spec.attributes) {
            if spec.required
                && !node
                    .attributes
                    .iter()
                    .any(|attribute| attribute.name == spec.name)
            {
                let message = format!(":::{} requires {}=\"...\"", node.name, spec.name);
                self.report(node.name_range, message, Severity::Error);
            }
        }
        self.check_unknown_attributes(node);
    }

    fn check_embed(&mut self, node: &Node) {
        if let Some(url) = node.attributes.iter().find(|item| item.name == "url") {
            let lower = url.value.to_ascii_lowercase();
            if !(lower.starts_with("http://") || lower.starts_with("https://")) {
                self.report(
                    url.value_range,
                    "The embed URL must start with http:// or https://; otherwise it renders as plain text.",
                    Severity::Warning,
                );
            }
        }
    }

    fn handle_conditional(
        &mut self,
        name: &str,
        rest: &str,
        line: u32,
        offset: u32,
        name_range: Range,
    ) {
        if name == "if" {
            if self.blocks.len() >= MAX_DEPTH {
                self.report(
                    name_range,
                    format!(":::if nests at most {MAX_DEPTH} levels deep."),
                    Severity::Error,
                );
            }
            self.conditionals.push(ConditionalBlock {
                lines: vec![line],
                close_line: None,
            });
            self.blocks.push(BlockOpen {
                block: self.conditionals.len() - 1,
                saw_else: false,
                text: js_trim(rest).to_owned(),
            });
            self.check_condition(rest, line, offset, name_range);
            return;
        }
        let Some(top) = self
            .blocks
            .last()
            .filter(|top| !(top.saw_else && name != "endif"))
        else {
            self.report(
                name_range,
                format!("':::{name}' has no matching :::if"),
                Severity::Error,
            );
            return;
        };
        let block = top.block;
        if name == "elif" {
            self.conditionals[block].lines.push(line);
            self.check_condition(rest, line, offset, name_range);
            return;
        }
        if !js_trim(rest).is_empty() {
            self.report(
                name_range,
                format!(":::{name} takes nothing after it."),
                Severity::Warning,
            );
        }
        if name == "else" {
            if let Some(open) = self.blocks.last_mut() {
                open.saw_else = true;
            }
            self.conditionals[block].lines.push(line);
            return;
        }
        self.conditionals[block].close_line = Some(line);
        self.blocks.pop();
    }

    fn check_condition(&mut self, rest: &str, line: u32, offset: u32, name_range: Range) {
        if js_trim(rest).is_empty() {
            self.report(
                name_range,
                "Expected a condition after the keyword.",
                Severity::Error,
            );
            return;
        }
        self.check_expression(rest, line, offset, true);
    }

    fn check_expression(&mut self, source: &str, line: u32, offset: u32, block_condition: bool) {
        let whole = Range::line(line, offset, offset + len16(source));
        let parsed = tokenize(source).and_then(|tokens| Ok((tokens, Parser::complete(source)?)));
        let (tokens, expr) = match parsed {
            Ok(parsed) => parsed,
            Err(message) => {
                let range = error_position(&message)
                    .map_or(whole, |at| Range::line(line, offset + at, offset + at + 1));
                self.report(range, message, Severity::Error);
                return;
            }
        };
        let tokens: Vec<&Token> = tokens.iter().collect();
        self.collect_refs(
            &tokens,
            &|pos, length| Range::line(line, offset + pos, offset + pos + length),
            false,
            block_condition,
        );
        walk(&expr, &mut |node| self.check_get(node, whole));
    }

    fn collect_refs(
        &mut self,
        tokens: &[&Token],
        at: &dyn Fn(u32, u32) -> Range,
        in_define: bool,
        block_condition: bool,
    ) {
        let mut braces = 0i32;
        let kind = |index: Option<usize>| {
            index
                .and_then(|index| tokens.get(index))
                .map(|token| token.kind)
        };
        for (index, token) in tokens.iter().enumerate() {
            match token.kind {
                Kind::LBrace => braces += 1,
                Kind::RBrace => braces -= 1,
                _ => {}
            }
            if token.kind != Kind::Ident {
                continue;
            }
            let previous = kind(index.checked_sub(1));
            let next = kind(Some(index + 1));
            if previous == Some(Kind::Dot) || next == Some(Kind::LParen) || token.value == "null" {
                continue;
            }
            if braces > 0
                && next == Some(Kind::Colon)
                && matches!(previous, Some(Kind::LBrace | Kind::Comma))
            {
                continue;
            }
            let pos = u32_of(token.pos);
            if token.value == "this" {
                if !in_define {
                    self.report(
                        at(pos, 4),
                        "this.* is only valid inside a :::define block",
                        Severity::Error,
                    );
                    continue;
                }
                let member = (next == Some(Kind::Dot))
                    .then(|| tokens.get(index + 2))
                    .flatten()
                    .filter(|member| member.kind == Kind::Ident);
                if let Some(member) = member {
                    let range = at(u32_of(member.pos), len16(&member.value));
                    self.variable_refs.push(VariableRef {
                        name: member.value.clone(),
                        range,
                    });
                    if !self.defined.contains(&member.value) {
                        let message = format!(
                            "'{}' is undefined, or referenced before it was defined",
                            member.value
                        );
                        self.report(range, message, Severity::Error);
                    }
                }
                continue;
            }
            let range = at(pos, len16(&token.value));
            if in_define {
                let message = format!(
                    "'{0}' is not valid here — use this.{0} inside :::define",
                    token.value
                );
                self.report(range, message, Severity::Error);
                continue;
            }
            self.variable_refs.push(VariableRef {
                name: token.value.clone(),
                range,
            });
            if !self.defined.contains(&token.value) {
                let hint = if block_condition && !self.has_define {
                    " (block conditionals without a :::define block can only use get())"
                } else {
                    ""
                };
                let message = format!("'{}' is undefined{hint}", token.value);
                self.report(range, message, Severity::Error);
            }
        }
    }

    fn check_get(&mut self, node: &Expr, whole: Range) {
        let Expr::Get { url, path } = node else {
            return;
        };
        if let Expr::Str(url) = url.as_ref()
            && let Some(problem) = url_problem(url)
        {
            self.report(whole, problem, Severity::Error);
        }
        if let Expr::Str(path) = path.as_ref()
            && let Some(problem) = path_problem(path)
        {
            self.report(whole, problem, Severity::Error);
        }
    }

    fn scan_interpolations(&mut self, source: &str, line: u32) {
        let source16: Vec<u16> = source.encode_utf16().collect();
        let text = mask_code_spans(&source16);
        let open: Vec<u16> = "${".encode_utf16().collect();
        let mut next = find16(&text, &open, 0);
        while let Some(index) = next {
            let backslashes = text[..index]
                .iter()
                .rev()
                .take_while(|&&unit| unit == u16::from(b'\\'))
                .count();
            if backslashes % 2 == 1 {
                next = find16(&text, &open, index + 2);
                continue;
            }
            let Some(end) = find_expression_end(&text, index + 1) else {
                if self.has_define {
                    self.report(
                        Range::line(line, u32_of(index), u32_of(source16.len())),
                        "This ${ is never closed with }.",
                        Severity::Error,
                    );
                }
                return;
            };
            let whole = Range::line(line, u32_of(index), u32_of(end + 1));
            let inner = String::from_utf16_lossy(&source16[index + 2..end]);
            if self.has_define {
                self.check_interpolation(&inner, line, u32_of(index + 2), whole);
            } else {
                self.report(
                    whole,
                    "Interpolation only works in a document that starts with a :::define block; this renders as written.",
                    Severity::Hint,
                );
            }
            next = find16(&text, &open, end + 1);
        }
    }

    fn check_interpolation(&mut self, inner: &str, line: u32, offset: u32, whole: Range) {
        let Some((lead, word, rest)) = inline_keyword(inner) else {
            if js_trim(inner).is_empty() {
                self.report(whole, "Empty ${}.", Severity::Error);
                return;
            }
            self.check_expression(inner, line, offset, false);
            return;
        };
        let rest_offset = offset + len16(lead) + len16(word);
        let condition = js_trim(rest);
        if word == "if" {
            if self.inline.len() >= MAX_INLINE_DEPTH {
                self.report(
                    whole,
                    "${if} is nested more than 8 levels deep",
                    Severity::Error,
                );
            }
            self.inline.push(InlineOpen {
                range: whole,
                saw_else: false,
                text: condition.to_owned(),
            });
            if condition.is_empty() {
                self.report(whole, "Expected a condition after ${if.", Severity::Error);
            } else {
                self.check_expression(rest, line, rest_offset, false);
            }
            return;
        }
        if self
            .inline
            .last()
            .is_none_or(|top| top.saw_else && word != "endif")
        {
            self.report(
                whole,
                format!("${{{word}}} has no matching ${{if}}"),
                Severity::Error,
            );
            return;
        }
        if word == "elif" {
            if condition.is_empty() {
                self.report(whole, "Expected a condition after ${elif.", Severity::Error);
            } else {
                self.check_expression(rest, line, rest_offset, false);
            }
            return;
        }
        if !condition.is_empty() {
            self.report(
                whole,
                format!("${{{word}}} takes nothing after it."),
                Severity::Error,
            );
        }
        if word == "else" {
            if let Some(open) = self.inline.last_mut() {
                open.saw_else = true;
            }
        } else {
            self.inline.pop();
        }
    }

    #[allow(clippy::too_many_lines)]
    fn check_define_block(&mut self, open: u32, close: u32) -> Vec<DefineEntry> {
        let start_line = open + 1;
        let body_lines = &self.lines[start_line as usize..close as usize];
        let body_text = body_lines.join("\n");
        let body16: Vec<u16> = body_text.encode_utf16().collect();
        let mut line_starts = Vec::with_capacity(body_lines.len());
        let mut total = 0;
        for body_line in body_lines {
            line_starts.push(total);
            total += len16(body_line) + 1;
        }
        let position = |offset: u32| {
            let mut index = line_starts.len().saturating_sub(1);
            while index > 0 && line_starts[index] > offset {
                index -= 1;
            }
            Position {
                line: start_line + u32_of(index),
                character: offset - line_starts.get(index).copied().unwrap_or(0),
            }
        };
        let span = |from: usize, to: usize| Range {
            start: position(u32_of(from)),
            end: position(u32_of(to)),
        };
        let open_range = self.line_range(open);
        let report_error = |state: &mut Self, message: String| {
            let range = error_position(&message)
                .map_or(open_range, |at| span(at as usize, at as usize + 1));
            state.report(range, message, Severity::Error);
        };

        let tokens = match tokenize(&body_text) {
            Ok(tokens) => tokens,
            Err(message) => {
                report_error(self, message);
                return Vec::new();
            }
        };

        let mut starts = Vec::new();
        let mut depth = 0i32;
        for (index, token) in tokens.iter().enumerate() {
            match token.kind {
                Kind::LBrace | Kind::LBracket | Kind::LParen => depth += 1,
                Kind::RBrace | Kind::RBracket | Kind::RParen => depth -= 1,
                _ => {}
            }
            let previous = index.checked_sub(1).map(|index| tokens[index].kind);
            if depth == 0
                && token.kind == Kind::Ident
                && tokens.get(index + 1).map(|token| token.kind) == Some(Kind::Colon)
                && matches!(previous, None | Some(Kind::Newline | Kind::Comma))
            {
                starts.push(index);
            }
        }

        if starts.is_empty() {
            self.report(
                open_range,
                "A :::define block needs at least one entry.",
                Severity::Error,
            );
            return Vec::new();
        }

        let assignments = match Parser::new(&body_text).and_then(|mut parser| parser.define_block())
        {
            Ok(assignments) => Some(assignments),
            Err(message) => {
                report_error(self, message);
                None
            }
        };

        let mut entries = Vec::with_capacity(starts.len());
        for (n, &start) in starts.iter().enumerate() {
            let key = &tokens[start];
            let mut end_index = starts.get(n + 1).map_or(tokens.len() - 1, |next| next - 1);
            while end_index > start + 1
                && matches!(
                    tokens[end_index].kind,
                    Kind::Newline | Kind::Comma | Kind::Eof
                )
            {
                end_index -= 1;
            }
            let value_tokens: Vec<&Token> = tokens
                .get(start + 2..end_index + 1)
                .unwrap_or_default()
                .iter()
                .filter(|token| token.kind != Kind::Eof)
                .collect();
            let value_from = value_tokens
                .first()
                .map_or(key.pos + len16(&key.value) as usize, |token| token.pos);
            let value_end = value_tokens
                .last()
                .map_or(value_from, |token| token_end(&body16, token));
            let key_range = span(key.pos, key.pos + len16(&key.value) as usize);
            let value_range = span(value_from, value_end);
            let text = String::from_utf16_lossy(
                &body16[value_from.min(body16.len())..value_end.min(body16.len())],
            );
            if !is_valid_identifier(&key.value) {
                let message = format!(
                    "'{}' is not a valid variable name (check reserved words / naming rules)",
                    key.value
                );
                self.report(key_range, message, Severity::Error);
            } else if self.defined.contains(&key.value) {
                let message = format!("'{}' is already defined", key.value);
                self.report(key_range, message, Severity::Error);
            }
            self.collect_refs(
                &value_tokens,
                &|pos, length| span(pos as usize, (pos + length) as usize),
                true,
                false,
            );
            if let Some((_, value)) = assignments.as_ref().and_then(|items| items.get(n)) {
                walk(value, &mut |node| self.check_get(node, value_range));
            }
            entries.push(DefineEntry {
                name: key.value.clone(),
                key_range,
                value_text: js_trim(&text).to_owned(),
                value_range,
            });
            if is_valid_identifier(&key.value) {
                self.defined.insert(key.value.clone());
            }
        }
        entries
    }
}

use scan::error_position;
