use super::evaluate::{Context, Scope};
use super::fetcher::DocumentFetcher;
use super::lexer::Source;
use super::parser::Parser;
use crate::placeholders::{Store, protect_fenced_code, protect_inline_code};

pub(crate) const INTERPOLATION: &str = "INTERPOLATION";

const MAX_EXPRESSION_LENGTH: usize = 2000;

const MAX_SCAN_STEPS: usize = 2_000_000;

pub(super) struct Token {
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) expression: String,
}

pub(super) fn scan(source: &Source) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut budget = MAX_SCAN_STEPS;
    let mut index = 0;
    while index < source.len() && budget > 0 {
        let ch = source.at(index);
        if ch == Some('\\') {
            index += 2;
            continue;
        }
        if ch == Some('$') && source.at(index + 1) == Some('{') {
            let close = source.expression_end(index + 1, index + 1 + MAX_EXPRESSION_LENGTH);
            budget =
                budget.saturating_sub(close.map_or(MAX_EXPRESSION_LENGTH, |close| close - index));
            if let Some(close) = close {
                tokens.push(Token {
                    start: index,
                    end: close + 1,
                    expression: source.slice(index + 2, close),
                });
                index = close + 1;
                continue;
            }
        }
        index += 1;
        budget = budget.saturating_sub(1);
    }
    tokens
}

pub(crate) fn error_marker(message: &str) -> String {
    let escaped = message
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!("<span class=\"mdrs-define-error\" title=\"{escaped}\">[define error]</span>")
}

fn evaluate(expression: &str, scope: &Scope, fetcher: &DocumentFetcher<'_>) -> String {
    let context = Context {
        scope,
        allow_this: false,
        fetcher,
    };
    match Parser::complete(expression).and_then(|expr| context.evaluate(&expr)) {
        Ok(value) => value.display(),
        Err(message) => error_marker(&message),
    }
}

pub(crate) fn check_body(body: &str, scope: &Scope, fetcher: &DocumentFetcher<'_>) -> Vec<String> {
    let mut code = Store::default();
    let text = protect_fenced_code(body, &mut code);
    let text = protect_inline_code(&text, &mut code);
    let source = Source::new(&text);
    let context = Context {
        scope,
        allow_this: false,
        fetcher,
    };
    let mut errors: Vec<String> = scan(&source)
        .iter()
        .rev()
        .filter_map(|token| {
            Parser::complete(&token.expression)
                .and_then(|expr| context.evaluate(&expr))
                .err()
        })
        .collect();
    errors.reverse();
    errors
}

pub(crate) fn protect(markdown: &str, store: &mut Store) -> String {
    let mut code = Store::default();
    let text = protect_fenced_code(markdown, &mut code);
    let text = protect_inline_code(&text, &mut code);
    let source = Source::new(&text);
    let mut output = String::with_capacity(text.len());
    let mut cursor = 0;
    for token in scan(&source) {
        output.push_str(&source.slice(cursor, token.start));
        output.push_str(&store.key(INTERPOLATION, source.slice(token.start, token.end)));
        cursor = token.end;
    }
    output.push_str(&source.slice(cursor, source.len()));
    code.restore(&output)
}

pub(crate) fn resolve(
    text: &str,
    store: &Store,
    scope: &Scope,
    fetcher: &DocumentFetcher<'_>,
) -> String {
    let mut output = text.to_owned();
    for (key, span) in store.entries() {
        if !output.contains(key.as_str()) {
            continue;
        }
        let source = Source::new(span);
        let tokens = scan(&source);
        let replacement = match tokens.as_slice() {
            [token] if token.start == 0 => evaluate(&token.expression, scope, fetcher),
            _ => span.clone(),
        };
        output = output.replace(key.as_str(), &replacement);
    }
    output
}

#[cfg(test)]
mod tests {
    use super::super::fetcher::NoFetcher;
    use super::super::values::Value;
    use super::*;

    #[test]
    fn scans_tokens_skipping_escapes_and_unclosed_braces() {
        let source = Source::new("\\${a} ${b} ${c ${'}'} x");
        let tokens = scan(&source);
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].expression, "b");
        assert_eq!(tokens[1].expression, "'}'");
        let long = format!("${{{}}}", "x".repeat(MAX_EXPRESSION_LENGTH));
        assert!(scan(&Source::new(&long)).is_empty());
    }

    #[test]
    fn protects_and_resolves_outside_code() {
        let mut scope = Scope::default();
        scope.insert("a".to_owned(), Value::Number(1.0));
        let fetcher = DocumentFetcher::new(&NoFetcher);
        let mut store = Store::default();
        let text = protect("${a} `${a}`\n```\n${a}\n```\n${b} ${a}", &mut store);
        assert_eq!(store.entries().len(), 3);
        assert_eq!(
            resolve(&text, &store, &scope, &fetcher),
            "1 `${a}`\n```\n${a}\n```\n<span class=\"mdrs-define-error\" title=\"&#39;b&#39; is undefined\">[define error]</span> 1"
                .replace("&#39;", "'")
        );
        let mut odd = Store::default();
        let key = odd.key(INTERPOLATION, "not ${a}".to_owned());
        assert_eq!(
            resolve(&format!("{key}!"), &odd, &scope, &fetcher),
            "not ${a}!"
        );
        assert_eq!(resolve("none", &odd, &scope, &fetcher), "none");
        assert_eq!(
            error_marker("<a & \"b\">"),
            "<span class=\"mdrs-define-error\" title=\"&lt;a &amp; &quot;b&quot;&gt;\">[define error]</span>"
        );
    }
}
