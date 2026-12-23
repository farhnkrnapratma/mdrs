use crate::oracle_tests::canonical;
use crate::{
    Diagrams, NoFetcher, RenderOptions, check_get_url, decode_html_entities, extract_frontmatter,
    import_post_document, markdown_to_plain_text, prepare_markdown_page, render_markdown_unsafe,
    resolve_defines, sanitize_html, sanitize_url, uses_live_data, validate_define_for_save,
};
use serde_json::{Value, json};

const YAML_REASON: &str = "Frontmatter is not valid YAML: ";

fn message(text: &str) -> &str {
    text.find(YAML_REASON)
        .map_or(text, |at| &text[..at + YAML_REASON.len()])
}

fn optional_message(value: &Value) -> Value {
    value
        .as_str()
        .map_or(Value::Null, |text| json!(message(text)))
}

fn settle<T>(result: Result<T, impl std::fmt::Display>, ok: impl FnOnce(T) -> Value) -> Value {
    result.map_or_else(|_| json!({"error": true}), |value| json!({"ok": ok(value)}))
}

fn expected_settled(value: &Value, ok: impl FnOnce(&Value) -> Value) -> Value {
    value
        .get("ok")
        .map_or_else(|| json!({"error": true}), |value| json!({"ok": ok(value)}))
}

fn compare(fixture: &Value) -> Vec<String> {
    let text = |value: &Value| value.as_str().expect("string").to_owned();
    let options = RenderOptions {
        internal_origins: fixture["options"]["internalOrigins"]
            .as_array()
            .expect("origins")
            .iter()
            .map(text)
            .collect(),
        diagrams: Diagrams::Placeholder,
    };
    let mut failures = Vec::new();
    let mut check = |area: &str, source: &str, expected: Value, actual: Value| {
        if expected != actual {
            let source: String = source.chars().take(80).collect();
            failures.push(format!(
                "{area} {source:?}\n  expected: {expected}\n  actual:   {actual}"
            ));
        }
    };
    for case in fixture["entities"].as_array().expect("entities") {
        let source = text(&case["source"]);
        check(
            "entities",
            &source,
            case["text"].clone(),
            json!(decode_html_entities(&source)),
        );
    }
    for case in fixture["sanitizeHtml"].as_array().expect("sanitizeHtml") {
        let source = text(&case["source"]);
        check(
            "sanitizeHtml",
            &source,
            case["html"].clone(),
            json!(sanitize_html(&source)),
        );
    }
    for case in fixture["sanitizeUrl"].as_array().expect("sanitizeUrl") {
        let source = text(&case["source"]);
        check(
            "sanitizeUrl",
            &source,
            case["url"].clone(),
            json!(sanitize_url(&source)),
        );
    }
    for case in fixture["checkGetUrl"].as_array().expect("checkGetUrl") {
        let source = text(&case["source"]);
        let expected = case
            .get("ok")
            .map_or_else(|| json!({"error": case["error"]}), |url| json!({"ok": url}));
        let actual = check_get_url(&source)
            .map_or_else(|error| json!({"error": error}), |url| json!({"ok": url}));
        check("checkGetUrl", &source, expected, actual);
    }
    for case in fixture["documents"].as_array().expect("documents") {
        let source = text(&case["source"]);
        check(
            "plainText",
            &source,
            case["plainText"].clone(),
            json!(markdown_to_plain_text(&source)),
        );
        check(
            "live",
            &source,
            case["live"].clone(),
            json!(uses_live_data(&source)),
        );
        let expected: Vec<Value> = case["validate"]
            .as_array()
            .expect("validate")
            .iter()
            .map(|issue| json!({"message": message(issue["message"].as_str().expect("message")), "key": issue.get("key")}))
            .collect();
        let actual: Vec<Value> = validate_define_for_save(&source, &NoFetcher)
            .iter()
            .map(|issue| json!({"message": message(&issue.message), "key": issue.key}))
            .collect();
        check("validate", &source, json!(expected), json!(actual));
        let found = extract_frontmatter(&source);
        let body_start = source.encode_utf16().count() - found.body.encode_utf16().count();
        check(
            "frontmatter",
            &source,
            json!({
                "data": case["frontmatter"]["data"],
                "bodyStart": case["frontmatter"]["bodyStart"],
                "error": optional_message(&case["frontmatter"]["error"]),
            }),
            json!({
                "data": found.data,
                "bodyStart": body_start,
                "error": found.error.as_deref().map(message),
            }),
        );
        let imported = import_post_document(&source);
        let wanted = &case["imported"];
        check(
            "imported",
            &source,
            json!({
                "title": wanted.get("title"), "excerpt": wanted.get("excerpt"),
                "tags": wanted.get("tags"), "body": wanted["body"],
                "ignored": wanted["ignored"], "error": optional_message(&wanted["error"]),
            }),
            json!({
                "title": imported.title, "excerpt": imported.excerpt, "tags": imported.tags,
                "body": imported.body, "ignored": imported.ignored,
                "error": imported.error.as_deref().map(message),
            }),
        );
        check(
            "page",
            &source,
            expected_settled(
                &case["page"],
                |page| json!({"html": canonical(page["html"].as_str().expect("html")), "headings": page["headings"]}),
            ),
            settle(prepare_markdown_page(&source, &options), |page| {
                let headings: Vec<Value> = page
                    .headings
                    .iter()
                    .map(|heading| json!({"id": heading.id, "text": heading.text, "level": heading.level}))
                    .collect();
                json!({"html": canonical(&page.html), "headings": headings})
            }),
        );
        check(
            "unsafe",
            &source,
            expected_settled(&case["unsafe"], |html| {
                json!(canonical(html.as_str().expect("html")))
            }),
            settle(
                render_markdown_unsafe(&source, &NoFetcher, &options),
                |html| json!(canonical(&html)),
            ),
        );
        check(
            "resolved",
            &source,
            expected_settled(&case["resolved"], Clone::clone),
            settle(resolve_defines(&source), |text| json!(text)),
        );
    }
    failures
}

#[test]
fn matches_the_api_fixture() {
    let fixture: Value =
        serde_json::from_str(include_str!("../tests/fixtures/api.json")).expect("fixture");
    let failures = compare(&fixture);
    assert!(
        failures.is_empty(),
        "{} differences:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
#[ignore = "needs a corpus from scripts/gen-ts-fixtures.ts in MDRS_API_CORPUS"]
fn matches_the_api_fixture_on_a_corpus() {
    let path = std::env::var("MDRS_API_CORPUS").expect("MDRS_API_CORPUS");
    let fixture: Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("corpus")).expect("json");
    let failures = compare(&fixture);
    assert!(
        failures.is_empty(),
        "{} differences:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
