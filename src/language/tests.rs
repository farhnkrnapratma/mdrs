//! The language analysis against `tests/fixtures/language.json`. The fixture was recorded from
//! the retired `@mdrs/language-server` package (`scripts/gen-language-fixtures.ts`) and is kept
//! frozen as a regression snapshot.

use serde_json::{Value, json};

use super::*;

const URI: &str = "file:///doc.mdrs";

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../tests/fixtures/language.json")).expect("fixture")
}

fn is_word(unit: Option<u16>) -> bool {
    unit.and_then(|unit| u8::try_from(unit).ok())
        .is_some_and(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

/// The positions `gen-language-fixtures.ts` samples.
fn positions(lines: &[String]) -> Vec<Position> {
    let mut result = Vec::new();
    for (line, text) in lines.iter().enumerate() {
        let units: Vec<u16> = text.encode_utf16().collect();
        let at = |index: Option<usize>| index.and_then(|index| units.get(index).copied());
        for character in 0..=units.len() {
            let before = at(character.checked_sub(1));
            let here = at(Some(character));
            let edge =
                character == 0 || character == units.len() || is_word(before) != is_word(here);
            let second = is_word(before) && !is_word(at(character.checked_sub(2))) && is_word(here);
            if edge || second {
                result.push(Position {
                    line: u32::try_from(line).expect("line"),
                    character: u32::try_from(character).expect("column"),
                });
            }
        }
    }
    result
}

/// A completion list as the fixture stores it: the shared range and the items without it.
fn stored_completion(items: Vec<Value>, values: &[Value]) -> Value {
    if items.is_empty() {
        return Value::Null;
    }
    let range = items[0]["textEdit"]["range"].clone();
    let items: Vec<Value> = items
        .into_iter()
        .map(|mut item| {
            item["textEdit"]
                .as_object_mut()
                .expect("text edit")
                .remove("range");
            let index = values.iter().position(|value| *value == item);
            index.map_or(item, |index| json!(index))
        })
        .collect();
    json!({ "range": range, "items": items })
}

/// yaml-rust2 words YAML errors and places their marks differently from js-yaml, so only
/// the presence of a frontmatter error is compared.
fn yaml_wording(analysis: &mut Value) {
    for diagnostic in analysis["diagnostics"].as_array_mut().expect("diagnostics") {
        if diagnostic["message"]
            .as_str()
            .is_some_and(|message| message.starts_with("Invalid frontmatter YAML: "))
        {
            diagnostic["message"] = json!("Invalid frontmatter YAML");
            diagnostic["range"] = Value::Null;
        }
    }
}

fn non_empty(value: Value) -> Option<Value> {
    match &value {
        Value::Null => None,
        Value::Array(items) if items.is_empty() => None,
        _ => Some(value),
    }
}

#[test]
fn matches_the_language_fixture() {
    let fixture = fixture();
    let values = fixture["values"].as_array().expect("values");
    let mut failures = Vec::new();

    let directives = serde_json::to_value(directives()).expect("directives");
    if directives != fixture["directives"] {
        failures.push("DIRECTIVES differ".to_owned());
    }
    for pair in fixture["urls"].as_array().expect("urls") {
        let url = pair[0].as_str().expect("url");
        if json!(url_problem(url)) != pair[1] {
            failures.push(format!("url_problem({url}) = {:?}", url_problem(url)));
        }
    }
    for pair in fixture["paths"].as_array().expect("paths") {
        let path = pair[0].as_str().expect("path");
        if json!(path_problem(path)) != pair[1] {
            failures.push(format!("path_problem({path}) = {:?}", path_problem(path)));
        }
    }

    for (number, document) in fixture["documents"]
        .as_array()
        .expect("documents")
        .iter()
        .enumerate()
    {
        let text = document["text"].as_str().expect("text");
        let analysis = analyze(text);
        let label = |what: &str| {
            format!(
                "document {number} ({:?}): {what}",
                &text[..text.len().min(40)]
            )
        };
        let mut got = serde_json::to_value(&analysis).expect("analysis");
        let mut want = document["analysis"].clone();
        yaml_wording(&mut got);
        yaml_wording(&mut want);
        if got != want {
            for key in got.as_object().expect("object").keys() {
                if got[key] != want[key] {
                    failures.push(label(&format!(
                        "analysis.{key}\n  rust:    {}\n  fixture: {}",
                        got[key], want[key]
                    )));
                }
            }
        }
        if json!(document_symbols(&analysis)) != document["symbols"] {
            failures.push(label("symbols"));
        }
        if json!(folding_ranges(&analysis)) != document["folding"] {
            failures.push(label("folding"));
        }
        for (index, position) in positions(&analysis.lines).into_iter().enumerate() {
            let expected = &document["at"][index.to_string()];
            let results = [
                (
                    "complete",
                    non_empty(stored_completion(complete(&analysis, position), values)),
                ),
                ("hover", hover(&analysis, position)),
                ("definition", definition(&analysis, URI, position)),
                (
                    "references",
                    non_empty(json!(references(&analysis, URI, position, true))),
                ),
                (
                    "highlights",
                    non_empty(json!(document_highlights(&analysis, position))),
                ),
            ];
            for (name, result) in results {
                let want = expected
                    .get(name)
                    .and_then(Value::as_u64)
                    .map(|id| values[usize::try_from(id).expect("id")].clone());
                if result != want {
                    failures.push(label(&format!(
                        "{name} at {}:{}\n  rust:    {}\n  fixture: {}",
                        position.line,
                        position.character,
                        result.unwrap_or_default(),
                        want.unwrap_or_default()
                    )));
                }
            }
        }
    }

    assert!(
        failures.is_empty(),
        "{} differences from tests/fixtures/language.json:\n{}",
        failures.len(),
        failures
            .iter()
            .take(25)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn covers_cases_outside_the_corpus() {
    // Blank frontmatter is valid, and an unclosed `${` only matters once `:::define` is on.
    assert_eq!(analyze("---\n  \n---\nbody ${x").diagnostics, Vec::new());
    assert_eq!(
        url_problem("https://:secret@example.com").as_deref(),
        Some("get() URLs cannot carry a username or password.")
    );
    // Frontmatter fences may carry trailing blanks; other text after `---` is no fence.
    assert!(
        analyze("--- \t\ntitle: a\n...  \nBody")
            .frontmatter
            .is_some()
    );
    assert!(analyze("----\ntitle: a\n---\nBody").frontmatter.is_none());
    // Escaped quotes inside strings, in `:::define` and in interpolations.
    let analysis = analyze(":::define\nx: 'a\\'b'\n:::\n${'c\\'d' + x}");
    assert_eq!(analysis.diagnostics, Vec::new());
    assert_eq!(
        analysis.define.expect("define").entries[0].value_text,
        "'a\\'b'"
    );
    assert_eq!(path_problem(".[\"a\\\"b\"]"), None);
    for path in [".[\"a\\", ".[\"a\"", ".[\"a\"x", ".[\"abc"] {
        assert!(path_problem(path).is_some(), "{path}");
    }
}

#[test]
fn reports_deeply_nested_expressions_instead_of_overflowing() {
    let deep = format!("{}1{}", "(".repeat(100_000), ")".repeat(100_000));
    let analysis = analyze(&format!(":::define\nx: {deep}\n:::\n\n${{x}}\n"));
    assert!(
        analysis
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("nest at most 64 levels deep")),
        "{:?}",
        analysis.diagnostics
    );
}
