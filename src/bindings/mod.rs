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
}
