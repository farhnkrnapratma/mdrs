#[cfg(all(feature = "napi", not(target_arch = "wasm32")))]
mod node;
#[cfg(feature = "wasm")]
mod wasm;

fn diagrams(value: Option<&str>) -> Result<crate::Diagrams, String> {
    match value {
        None | Some("pelers") => Ok(crate::Diagrams::Pelers),
        Some("placeholder") => Ok(crate::Diagrams::Placeholder),
        Some(other) => Err(format!(
            "Unknown diagrams option \"{other}\"; expected \"pelers\" or \"placeholder\"."
        )),
    }
}

type Entry = Result<serde_json::Value, String>;

type Responses = rustc_hash::FxHashMap<String, Entry>;

fn entry(url: &str, value: serde_json::Value) -> Result<Entry, String> {
    let invalid = || {
        format!(
            "Invalid MDRS responses: the entry for {url} must be {{\"data\": …}} or {{\"error\": \"…\"}}"
        )
    };
    let serde_json::Value::Object(mut fields) = value else {
        return Err(invalid());
    };
    let error = fields.remove("error");
    let data = fields.remove("data").unwrap_or_default();
    if !fields.is_empty() {
        return Err(invalid());
    }
    match error {
        None => Ok(Ok(data)),
        Some(serde_json::Value::String(message)) => Ok(Err(message)),
        Some(_) => Err(invalid()),
    }
}

fn responses(json: &str) -> Result<Responses, String> {
    let entries: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(json).map_err(|error| format!("Invalid MDRS responses: {error}"))?;
    entries
        .into_iter()
        .map(|(url, value)| {
            let entry = entry(&url, value)?;
            Ok((url::Url::parse(&url).map_or(url, String::from), entry))
        })
        .collect()
}

fn answer(responses: &Responses, url: &str) -> Entry {
    responses
        .get(url)
        .cloned()
        .unwrap_or_else(|| Err(format!("No response was provided for {url}")))
}

fn issues(issues: &[crate::DefineIssue]) -> serde_json::Value {
    issues
        .iter()
        .map(|issue| match &issue.key {
            Some(key) => serde_json::json!({"message": issue.message, "key": key}),
            None => serde_json::json!({"message": issue.message}),
        })
        .collect()
}

fn with_responses<T>(
    responses_json: Option<&str>,
    work: impl FnOnce(&dyn crate::Fetcher) -> T,
) -> Result<T, String> {
    match responses_json {
        None => Ok(work(&crate::NoFetcher)),
        Some(json) => {
            let map = responses(json)?;
            Ok(work(&|url: &str| answer(&map, url)))
        }
    }
}

fn render_unsafe(
    markdown: &str,
    responses_json: Option<&str>,
    options: &crate::RenderOptions,
) -> Result<String, String> {
    with_responses(responses_json, |fetcher| {
        crate::render_markdown_unsafe(markdown, fetcher, options).map_err(|error| error.to_string())
    })?
}

fn validation_json(markdown: &str, responses_json: Option<&str>) -> Result<String, String> {
    with_responses(responses_json, |fetcher| {
        let errors = crate::validate_define_for_save(markdown, fetcher);
        serde_json::json!({"ok": errors.is_empty(), "errors": issues(&errors)}).to_string()
    })
}

fn validation_urls(markdown: &str, responses_json: Option<&str>) -> Result<Vec<String>, String> {
    with_responses(responses_json, |fetcher| {
        crate::get_validation_urls(markdown, fetcher)
    })
}

/// Adds each present optional field; absent ones stay `undefined` in JavaScript.
fn with_optional(
    mut value: serde_json::Value,
    fields: impl IntoIterator<Item = (&'static str, Option<serde_json::Value>)>,
) -> String {
    for (key, field) in fields {
        if let Some(field) = field {
            value[key] = field;
        }
    }
    value.to_string()
}

fn frontmatter_json(markdown: &str) -> String {
    let found = crate::extract_frontmatter(markdown);
    with_optional(
        serde_json::json!({"data": found.data, "body": found.body}),
        [("error", found.error.map(Into::into))],
    )
}

fn imported_json(text: &str) -> String {
    let post = crate::import_post_document(text);
    with_optional(
        serde_json::json!({"body": post.body, "ignored": post.ignored}),
        [
            ("title", post.title.map(Into::into)),
            ("excerpt", post.excerpt.map(Into::into)),
            ("tags", post.tags.map(Into::into)),
            ("error", post.error.map(Into::into)),
        ],
    )
}

fn define_block_json(markdown: &str) -> String {
    let block = crate::extract_define_block(markdown);
    serde_json::json!({"raw": block.raw, "body": block.body, "errors": issues(&block.errors)})
        .to_string()
}

fn headings_json(html: &str) -> String {
    crate::extract_headings(html)
        .into_iter()
        .map(|heading| {
            serde_json::json!({"id": heading.id, "text": heading.text, "level": heading.level})
        })
        .collect::<serde_json::Value>()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_normalized_urls_to_responses() {
        let map = responses(
            r#"{"https://Data.example":{"data":{"a":1}},"not a url":{},"https://e.example/":{"error":"HTTP 404"}}"#,
        )
        .expect("map");
        assert_eq!(
            answer(&map, "https://data.example/"),
            Ok(serde_json::json!({"a": 1}))
        );
        assert_eq!(answer(&map, "not a url"), Ok(serde_json::Value::Null));
        assert_eq!(
            answer(&map, "https://e.example/"),
            Err("HTTP 404".to_owned())
        );
        assert_eq!(
            answer(&map, "https://other.example/"),
            Err("No response was provided for https://other.example/".to_owned())
        );
        assert!(
            responses("[]")
                .unwrap_err()
                .starts_with("Invalid MDRS responses: ")
        );
        for bad in [r#"{"u":{"value":1}}"#, r#"{"u":1}"#, r#"{"u":{"error":1}}"#] {
            assert_eq!(
                responses(bad).unwrap_err(),
                r#"Invalid MDRS responses: the entry for u must be {"data": …} or {"error": "…"}"#
            );
        }
        assert!(diagrams(Some("x")).is_err());
    }

    #[test]
    fn typescript_constants_match_the_crate() {
        let constants = include_str!("../../ts/constants.ts");
        assert!(constants.contains(&format!("RENDER_VERSION = {};", crate::RENDER_VERSION)));
        let limit = crate::MAX_DOCUMENT_LENGTH.to_string();
        let (thousands, rest) = limit.split_at(limit.len() - 3);
        assert!(constants.contains(&format!("MAX_DOCUMENT_LENGTH = {thousands}_{rest};")));
    }

    #[test]
    fn renders_unsafe_html_with_and_without_responses() {
        let options = crate::RenderOptions::default();
        assert!(
            render_unsafe("# A", None, &options)
                .expect("render")
                .starts_with("<h1")
        );
        let source = ":::define\na: get('https://x.example/', '.a')\n:::\n${a}";
        assert!(
            render_unsafe(
                source,
                Some(r#"{"https://x.example/":{"data":{"a":"Ada"}}}"#),
                &options
            )
            .expect("render")
            .contains("Ada")
        );
        assert!(render_unsafe("x", Some("[]"), &options).is_err());
        assert!(
            render_unsafe(&"a".repeat(crate::MAX_DOCUMENT_LENGTH + 1), None, &options).is_err()
        );
    }

    #[test]
    fn serializes_structured_results() {
        assert_eq!(
            validation_json(":::define\n:::\n${x}", None).expect("json"),
            r#"{"ok":false,"errors":[{"message":"A :::define block needs at least one entry."}]}"#
        );
        let keyed = validation_json(
            ":::define\na: get('https://x.example/', '.a')\n:::",
            Some("{}"),
        )
        .expect("json");
        assert!(keyed.contains(r#""key":"a""#));
        assert!(validation_json("x", Some("[]")).is_err());
        assert_eq!(
            validation_urls(
                ":::define\na: 1\n:::\n:::if false\n${get('https://x.example/', '.a')}\n:::endif",
                None
            )
            .expect("urls"),
            ["https://x.example/"]
        );
        assert_eq!(
            frontmatter_json("---\nb: 1\na: 2\n---\nBody"),
            r#"{"data":{"b":1,"a":2},"body":"Body"}"#
        );
        assert!(frontmatter_json("---\n- a\n---\n").contains(r#""error":"#));
        assert_eq!(
            imported_json("---\ntitle: T\nexcerpt: E\ntags: a\nx: 1\n---\nB"),
            r#"{"body":"B","ignored":["x"],"title":"T","excerpt":"E","tags":["a"]}"#
        );
        assert!(imported_json("---\n- a\n---\n").contains(r#""error":"#));
        assert_eq!(
            define_block_json(":::define\n:::\nBody"),
            r#"{"raw":"","body":"Body","errors":[{"message":"A :::define block needs at least one entry."}]}"#
        );
        assert_eq!(
            headings_json("<h2 id=\"a\">A</h2>"),
            r#"[{"id":"a","text":"A","level":2}]"#
        );
    }
}
