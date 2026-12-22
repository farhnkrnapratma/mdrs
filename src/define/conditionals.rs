use super::block::is_js_space;
use super::evaluate::{Context, Scope};
use super::fetcher::DocumentFetcher;
use super::interpolation::{error_marker, scan};
use super::lexer::Source;
use super::parser::Parser;
use super::values::Value;
use crate::placeholders::{Store, protect_fenced_code, protect_inline_code};

const MAX_BLOCK_DEPTH: usize = 16;

const MAX_INLINE_DEPTH: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    If,
    Elif,
    Else,
    Endif,
}

struct Directive {
    kind: Kind,
    condition: Option<String>,
}

enum Node {
    Leaf(String),
    Group(Group),
}

struct Group {
    branches: Vec<(Option<String>, Vec<Node>)>,
    has_else: bool,
}

struct Stack {
    root: Vec<Node>,
    open: Vec<(Group, usize)>,
    max_depth: usize,
}

impl Stack {
    fn new(max_depth: usize) -> Self {
        Self {
            root: Vec::new(),
            open: Vec::new(),
            max_depth,
        }
    }

    fn body(&mut self) -> &mut Vec<Node> {
        match self.open.last_mut() {
            Some((group, _)) => &mut group.branches.last_mut().expect("a branch").1,
            None => &mut self.root,
        }
    }

    fn apply(&mut self, next: Directive, start: usize) -> bool {
        if next.kind == Kind::If {
            if self.open.len() >= self.max_depth {
                return false;
            }
            let group = Group {
                branches: vec![(next.condition, Vec::new())],
                has_else: false,
            };
            self.open.push((group, start));
            return true;
        }
        let Some((top, _)) = self.open.last_mut() else {
            return false;
        };
        if next.kind == Kind::Endif {
            let (group, _) = self.open.pop().expect("an open group");
            self.body().push(Node::Group(group));
            return true;
        }
        if top.has_else {
            return false;
        }
        top.branches.push((next.condition, Vec::new()));
        top.has_else = next.kind == Kind::Else;
        true
    }
}

fn keyword(text: &str, ignore_case: bool) -> Option<(Kind, &str)> {
    let head = text.get(..5).unwrap_or(text);
    let lower = if ignore_case {
        head.to_ascii_lowercase()
    } else {
        head.to_owned()
    };
    [
        ("if", Kind::If),
        ("elif", Kind::Elif),
        ("else", Kind::Else),
        ("endif", Kind::Endif),
    ]
    .into_iter()
    .find(|(word, _)| lower.starts_with(word))
    .map(|(word, kind)| (kind, &text[word.len()..]))
}

fn directive(kind: Kind, condition: Option<&str>) -> Option<Directive> {
    let needs_condition = matches!(kind, Kind::If | Kind::Elif);
    (needs_condition == condition.is_some()).then(|| Directive {
        kind,
        condition: condition.map(str::to_owned),
    })
}

fn block_directive(line: &str) -> Option<Directive> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    let (kind, rest) = keyword(line.get(indent.min(3)..)?.strip_prefix(":::")?, true)?;
    let tail = rest.trim_end_matches([' ', '\t']);
    if tail.is_empty() {
        return directive(kind, None);
    }
    let condition = tail.trim_start_matches([' ', '\t']);
    let valid = condition.len() < tail.len()
        && !condition.starts_with(is_js_space)
        && !condition.contains(['\r', '\n', '\u{2028}', '\u{2029}']);
    if valid {
        directive(kind, Some(condition))
    } else {
        None
    }
}

fn inline_directive(expression: &str) -> Option<Directive> {
    let (kind, rest) = keyword(expression.trim_start_matches(is_js_space), false)?;
    let condition = rest.trim_matches(is_js_space);
    if condition.is_empty() {
        return directive(kind, None);
    }
    if !rest.starts_with(is_js_space) {
        return None;
    }
    directive(kind, Some(condition))
}

struct Resolver<'a, 'f> {
    scope: &'a Scope,
    fetcher: &'a DocumentFetcher<'f>,
    validate: bool,
    errors: std::cell::RefCell<Vec<String>>,
}

impl Resolver<'_, '_> {
    fn condition(&self, source: &str) -> Result<bool, String> {
        let context = Context {
            scope: self.scope,
            allow_this: false,
            fetcher: self.fetcher,
        };
        match context.evaluate(&Parser::complete(source)?)? {
            Value::Bool(flag) => Ok(flag),
            value => Err(format!(
                "Expected a boolean condition, got a {}: {source}",
                value.type_name()
            )),
        }
    }

    fn pick(&self, group: Group) -> Result<Option<Vec<Node>>, String> {
        for (condition, body) in group.branches {
            match condition {
                None => return Ok(Some(body)),
                Some(source) if self.condition(&source)? => return Ok(Some(body)),
                Some(_) => {}
            }
        }
        Ok(None)
    }

    fn check_all(&self, group: Group, output: &mut Vec<String>) {
        for (condition, body) in group.branches {
            if let Some(source) = condition
                && let Err(message) = self.condition(&source)
            {
                self.errors.borrow_mut().push(message);
            }
            self.render(body, output);
        }
    }

    fn render(&self, nodes: Vec<Node>, output: &mut Vec<String>) {
        for node in nodes {
            match node {
                Node::Leaf(text) => output.push(text),
                Node::Group(group) if self.validate => self.check_all(group, output),
                Node::Group(group) => match self.pick(group) {
                    Ok(chosen) => {
                        if let Some(body) = chosen {
                            self.render(body, output);
                        }
                    }
                    Err(message) => {
                        output.push(error_marker(&message));
                        self.errors.borrow_mut().push(message);
                    }
                },
            }
        }
    }
}

fn parse_blocks(lines: &[&str], errors: &mut Vec<String>) -> Vec<Node> {
    let mut stack = Stack::new(MAX_BLOCK_DEPTH);
    for (index, line) in lines.iter().enumerate() {
        if let Some(next) = block_directive(line) {
            let kind = next.kind;
            if stack.apply(next, index) {
                continue;
            }
            if kind != Kind::If {
                errors.push(format!(
                    "'{}' has no matching :::if",
                    line.trim_matches(is_js_space)
                ));
            }
        }
        stack.body().push(Node::Leaf((*line).to_owned()));
    }
    if let Some((group, start)) = stack.open.first() {
        let condition = group.branches[0].0.as_deref().unwrap_or_default();
        errors.push(format!("':::if {condition}' is never closed with :::endif"));
        let start = *start;
        stack.root.extend(
            lines[start..]
                .iter()
                .map(|line| Node::Leaf((*line).to_owned())),
        );
    }
    stack.root
}

fn parse_inline(text: &str, errors: &mut Vec<String>) -> Vec<Node> {
    let source = Source::new(text);
    let mut stack = Stack::new(MAX_INLINE_DEPTH);
    let mut cursor = 0;
    for token in scan(&source) {
        let Some(next) = inline_directive(&token.expression) else {
            continue;
        };
        if token.start > cursor {
            stack
                .body()
                .push(Node::Leaf(source.slice(cursor, token.start)));
        }
        cursor = token.end;
        let kind = next.kind;
        if stack.apply(next, token.start) {
            continue;
        }
        let message = match kind {
            Kind::If => format!("${{if}} is nested more than {MAX_INLINE_DEPTH} levels deep"),
            Kind::Elif => "${elif} has no matching ${if}".to_owned(),
            Kind::Else => "${else} has no matching ${if}".to_owned(),
            Kind::Endif => "${endif} has no matching ${if}".to_owned(),
        };
        stack.body().push(Node::Leaf(error_marker(&message)));
        errors.push(message);
    }
    if cursor < source.len() {
        stack
            .body()
            .push(Node::Leaf(source.slice(cursor, source.len())));
    }
    while let Some((group, _)) = stack.open.pop() {
        let condition = group.branches[0].0.as_deref().unwrap_or_default();
        let message = format!("'${{if {condition}}}' is never closed with ${{endif}}");
        let body = stack.body();
        body.push(Node::Leaf(error_marker(&message)));
        body.extend(group.branches.into_iter().flat_map(|(_, nodes)| nodes));
        errors.push(message);
    }
    stack.root
}

pub(crate) fn sources(markdown: &str) -> Vec<String> {
    markdown
        .split('\n')
        .filter_map(|line| {
            let line = line.strip_suffix('\r').unwrap_or(line);
            let directive = block_directive(line)?;
            matches!(directive.kind, Kind::If | Kind::Elif)
                .then_some(directive.condition)
                .flatten()
        })
        .collect()
}

pub(crate) fn resolve(
    markdown: &str,
    scope: &Scope,
    fetcher: &DocumentFetcher<'_>,
    inline: bool,
) -> String {
    resolve_checked(markdown, scope, fetcher, inline, false).0
}

pub(crate) fn resolve_checked(
    markdown: &str,
    scope: &Scope,
    fetcher: &DocumentFetcher<'_>,
    inline: bool,
    validate: bool,
) -> (String, Vec<String>) {
    let resolver = Resolver {
        scope,
        fetcher,
        validate,
        errors: std::cell::RefCell::default(),
    };
    let mut parse_errors = Vec::new();
    let mut code = Store::default();
    let text = protect_fenced_code(markdown, &mut code);
    let mut text = protect_inline_code(&text, &mut code);
    let lines: Vec<&str> = text.split('\n').collect();
    if lines.iter().any(|line| block_directive(line).is_some()) {
        let mut output = Vec::with_capacity(lines.len());
        let nodes = parse_blocks(&lines, &mut parse_errors);
        resolver.errors.borrow_mut().append(&mut parse_errors);
        resolver.render(nodes, &mut output);
        text = output.join("\n");
    }
    if inline && text.contains("${") {
        let mut output = Vec::new();
        let nodes = parse_inline(&text, &mut parse_errors);
        resolver.errors.borrow_mut().append(&mut parse_errors);
        resolver.render(nodes, &mut output);
        text = output.concat();
    }
    (code.restore(&text), resolver.errors.into_inner())
}

#[cfg(test)]
mod tests {
    use super::super::fetcher::NoFetcher;
    use super::*;

    fn run(markdown: &str, inline: bool) -> String {
        let mut scope = Scope::default();
        scope.insert("yes".to_owned(), Value::Bool(true));
        scope.insert("no".to_owned(), Value::Bool(false));
        scope.insert("n".to_owned(), Value::Number(1.0));
        let fetcher = DocumentFetcher::new(&NoFetcher);
        resolve(markdown, &scope, &fetcher, inline)
    }

    fn marker(message: &str) -> String {
        error_marker(message)
    }

    #[test]
    fn resolves_block_conditionals() {
        assert_eq!(
            run(
                ":::if no\na\n:::elif yes\nb\n:::else\nc\n:::endif\nd",
                false
            ),
            "b\nd"
        );
        assert_eq!(run("   :::IF no\na\n:::Else\nc\n:::endif", false), "c");
        assert_eq!(run(":::if no\na\n:::endif", false), "");
        assert_eq!(
            run(":::if n\na\n:::endif", false),
            marker("Expected a boolean condition, got a number: n")
        );
        assert_eq!(
            run(":::else\n:::endif x\n:::if\n", false),
            ":::else\n:::endif x\n:::if\n"
        );
        assert_eq!(run(":::if yes\n:::else\n:::else\nx\n:::endif", false), "");
        assert_eq!(
            run("a\n:::if yes\nb\n:::if no\nc\n:::endif", false),
            "a\n:::if yes\nb\n:::if no\nc\n:::endif"
        );
        assert_eq!(
            run("```\n:::if no\n```\n`:::if no`", false),
            "```\n:::if no\n```\n`:::if no`"
        );
        let deep = format!("{}x{}", ":::if yes\n".repeat(17), "\n:::endif".repeat(17));
        assert!(run(&deep, false).contains(":::if yes"));
        for line in [
            ":::ifyes",
            ":::if yes\r",
            ":::if \u{a0}yes",
            "    :::if yes",
            ":::if\u{2028}x",
            ":::iffy x",
        ] {
            assert!(block_directive(line).is_none(), "{line:?}");
        }
    }

    #[test]
    fn resolves_inline_conditionals() {
        assert_eq!(
            run("a ${if yes}b${elif no}c${else}d${endif} e", true),
            "a b e"
        );
        assert_eq!(run("${if no}b${else}d${endif}", true), "d");
        assert_eq!(run("${if no}b${endif}${n}", true), "${n}");
        assert_eq!(run("${if no}b${endif}", false), "${if no}b${endif}");
        assert_eq!(
            run("${else}x", true),
            format!("{}x", marker("${else} has no matching ${if}"))
        );
        assert_eq!(
            run("${elif yes}", true),
            marker("${elif} has no matching ${if}")
        );
        assert_eq!(
            run("${endif}", true),
            marker("${endif} has no matching ${if}")
        );
        assert_eq!(run("${if yes}a${else}b${else}c${endif}", true), "a");
        assert_eq!(
            run("${if yes}open", true),
            format!(
                "{}open",
                marker("'${if yes}' is never closed with ${endif}")
            )
        );
        let deep = "${if yes}".repeat(9) + "x" + &"${endif}".repeat(9);
        assert!(run(&deep, true).contains("${if} is nested more than 8 levels deep"));
        assert_eq!(
            run("${if n}x${endif}", true),
            marker("Expected a boolean condition, got a number: n")
        );
        assert!(inline_directive("iffy").is_none());
        assert!(inline_directive("if(x)").is_none());
        assert!(inline_directive("else x").is_none());
        assert!(inline_directive("if").is_none());
        assert!(inline_directive("IF yes").is_none());
    }
}
