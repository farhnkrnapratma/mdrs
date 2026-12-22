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

type Responses = rustc_hash::FxHashMap<String, serde_json::Value>;

fn responses(json: &str) -> Result<Responses, String> {
    let entries: rustc_hash::FxHashMap<String, serde_json::Value> =
        serde_json::from_str(json).map_err(|error| format!("Invalid MDRS responses: {error}"))?;
    Ok(entries
        .into_iter()
        .map(|(url, value)| {
            let key = url::Url::parse(&url).map_or(url, String::from);
            (key, value)
        })
        .collect())
}

fn answer(responses: &Responses, url: &str) -> Result<serde_json::Value, String> {
    responses
        .get(url)
        .cloned()
        .ok_or_else(|| format!("No response was provided for {url}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_normalized_urls_to_responses() {
        let map = responses(r#"{"https://Data.example":{"a":1},"not a url":2}"#).expect("map");
        assert_eq!(
            answer(&map, "https://data.example/"),
            Ok(serde_json::json!({"a": 1}))
        );
        assert_eq!(answer(&map, "not a url"), Ok(serde_json::json!(2)));
        assert_eq!(
            answer(&map, "https://other.example/"),
            Err("No response was provided for https://other.example/".to_owned())
        );
        assert!(
            responses("[]")
                .unwrap_err()
                .starts_with("Invalid MDRS responses: ")
        );
        assert!(diagrams(Some("x")).is_err());
    }
}
