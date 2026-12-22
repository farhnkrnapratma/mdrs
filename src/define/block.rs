use super::evaluate::{Context, Scope};
use super::fetcher::DocumentFetcher;
use super::identifiers::is_valid_identifier;
use super::parser::Parser;

pub(crate) fn is_js_space(ch: char) -> bool {
    matches!(
        ch,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

pub(crate) fn evaluate_define_block(raw: &str, fetcher: &DocumentFetcher<'_>) -> Scope {
    let mut scope = Scope::default();
    let Ok(assignments) = Parser::new(raw).and_then(|mut parser| parser.define_block()) else {
        return scope;
    };
    for (key, value) in assignments {
        if !is_valid_identifier(&key) || scope.contains_key(&key) {
            continue;
        }
        let context = Context {
            scope: &scope,
            allow_this: true,
            fetcher,
        };
        if let Ok(result) = context.evaluate(&value) {
            scope.insert(key, result);
        }
    }
    scope
}

fn closing_line_end(text: &str, at: usize) -> Option<usize> {
    let rest = text[at..].strip_prefix(":::")?;
    let after = rest.trim_start_matches([' ', '\t']);
    let end = text.len() - after.len();
    (after.is_empty() || after.starts_with('\n') || after.starts_with("\r\n")).then_some(end)
}

pub(crate) fn extract_define_block(markdown: &str) -> (Option<String>, String) {
    let trimmed = markdown.trim_start_matches(is_js_space);
    let opens = trimmed
        .get(..9)
        .is_some_and(|head| head.eq_ignore_ascii_case(":::define"));
    let Some(header_end) = trimmed.find('\n').filter(|_| opens) else {
        return (None, markdown.to_owned());
    };
    let start = header_end + 1;
    let mut found = None;
    for (offset, _) in trimmed[start..].match_indices('\n') {
        let newline = start + offset;
        if let Some(end) = closing_line_end(trimmed, newline + 1) {
            let content_end = if newline > start && trimmed.as_bytes()[newline - 1] == b'\r' {
                newline - 1
            } else {
                newline
            };
            found = Some((trimmed[start..content_end].to_owned(), end));
            break;
        }
    }
    let found = found.or_else(|| closing_line_end(trimmed, start).map(|end| (String::new(), end)));
    let Some((raw, end)) = found else {
        return (None, markdown.to_owned());
    };
    let body = &trimmed[end..];
    let body = body
        .strip_prefix("\r\n")
        .or_else(|| body.strip_prefix('\n'))
        .unwrap_or(body);
    (Some(raw), body.to_owned())
}

pub(crate) fn has_define_entries(raw: Option<&str>) -> bool {
    raw.is_some_and(|raw| {
        raw.split('\n')
            .map(|line| line.find("//").map_or(line, |at| &line[..at]))
            .any(|line| !line.trim_matches(is_js_space).is_empty())
    })
}

#[cfg(test)]
mod tests {
    use super::super::fetcher::NoFetcher;
    use super::super::values::Value;
    use super::*;

    #[test]
    fn extracts_the_leading_define_block() {
        assert_eq!(
            extract_define_block("\u{feff}\n :::DEFINE x\r\na: 1\r\n:::  \r\nBody"),
            (Some("a: 1".to_owned()), "Body".to_owned())
        );
        assert_eq!(
            extract_define_block(":::define\n:::\nBody"),
            (Some(String::new()), "Body".to_owned())
        );
        assert_eq!(
            extract_define_block(":::define\n\n:::"),
            (Some(String::new()), String::new())
        );
        assert_eq!(
            extract_define_block(":::define\n:::\nfoo\n:::\nrest"),
            (Some(":::\nfoo".to_owned()), "rest".to_owned())
        );
        for text in [
            "Body",
            ":::define",
            ":::define\na: 1",
            ":::define\na: 1\n:::x",
            ":::",
        ] {
            assert_eq!(
                extract_define_block(text),
                (None, text.to_owned()),
                "{text}"
            );
        }
    }

    #[test]
    fn detects_entries() {
        assert!(!has_define_entries(None));
        assert!(!has_define_entries(Some(" // only\n\u{a0}")));
        assert!(has_define_entries(Some("// x\na: 1")));
    }

    #[test]
    fn evaluates_blocks_skipping_bad_entries() {
        let fetcher = DocumentFetcher::new(&NoFetcher);
        let scope = evaluate_define_block(
            "a: 1\nget: 2\na: 3\nb: this.a + 1\nc: missing\nd: get('https://x.example/', '.v')",
            &fetcher,
        );
        assert_eq!(scope.get("a"), Some(&Value::Number(1.0)));
        assert_eq!(scope.get("b"), Some(&Value::Number(2.0)));
        assert_eq!(scope.len(), 2);
        assert!(evaluate_define_block("a 1", &fetcher).is_empty());
        assert!(is_js_space('\u{2005}'));
        assert!(!is_js_space('x'));
    }
}
