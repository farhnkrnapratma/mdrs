use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use crate::{RenderOptions, render_markdown_with_options};

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BindingRenderOptions {
    pub internal_origins: Option<Vec<String>>,
    pub diagrams: Option<String>,
}

impl BindingRenderOptions {
    fn into_options(self) -> Result<RenderOptions, JsError> {
        Ok(RenderOptions {
            diagrams: super::diagrams(self.diagrams.as_deref())
                .map_err(|error| JsError::new(&error))?,
            internal_origins: self.internal_origins.unwrap_or_default(),
        })
    }
}

#[wasm_bindgen(js_name = renderMarkdown)]
pub fn render(markdown: &str, options: JsValue) -> Result<String, JsError> {
    let options: BindingRenderOptions = if options.is_undefined() || options.is_null() {
        BindingRenderOptions::default()
    } else {
        serde_wasm_bindgen::from_value(options).map_err(|error| JsError::new(&error.to_string()))?
    };
    let render_options = options.into_options()?;
    render_markdown_with_options(markdown, &render_options)
        .map_err(|error| JsError::new(&error.to_string()))
}

fn responses(json: &str) -> Result<super::Responses, JsError> {
    super::responses(json).map_err(|error| JsError::new(&error))
}

#[wasm_bindgen(js_name = renderMarkdownWithResponses)]
pub fn render_with_responses(
    markdown: &str,
    responses_json: &str,
    options: JsValue,
) -> Result<String, JsError> {
    let options: BindingRenderOptions = if options.is_undefined() || options.is_null() {
        BindingRenderOptions::default()
    } else {
        serde_wasm_bindgen::from_value(options).map_err(|error| JsError::new(&error.to_string()))?
    };
    let render_options = options.into_options()?;
    let map = responses(responses_json)?;
    let fetch = |url: &str| super::answer(&map, url);
    crate::render_markdown_with_fetcher(markdown, &fetch, &render_options)
        .map_err(|error| JsError::new(&error.to_string()))
}

#[wasm_bindgen(js_name = getUrls)]
pub fn urls(markdown: &str, responses_json: &str) -> Result<Vec<String>, JsError> {
    let map = responses(responses_json)?;
    let fetch = |url: &str| super::answer(&map, url);
    crate::get_urls(markdown, &fetch).map_err(|error| JsError::new(&error.to_string()))
}

#[wasm_bindgen(js_name = isMdrsPath)]
pub fn is_path(path: &str) -> bool {
    crate::is_mdrs_path(std::path::Path::new(path))
}

#[wasm_bindgen(js_name = prepareMarkdownPage)]
pub fn prepare_page(markdown: &str, options: JsValue) -> Result<JsValue, JsError> {
    let options: BindingRenderOptions = if options.is_undefined() || options.is_null() {
        BindingRenderOptions::default()
    } else {
        serde_wasm_bindgen::from_value(options).map_err(|error| JsError::new(&error.to_string()))?
    };
    let render_options = options.into_options()?;
    let page = crate::prepare_markdown_page(markdown, &render_options)
        .map_err(|error| JsError::new(&error.to_string()))?;
    serde_wasm_bindgen::to_value(&page).map_err(|error| JsError::new(&error.to_string()))
}

#[wasm_bindgen(js_name = prepareMarkdownPageWithResponses)]
pub fn prepare_page_with_responses(
    markdown: &str,
    responses_json: &str,
    options: JsValue,
) -> Result<JsValue, JsError> {
    let options: BindingRenderOptions = if options.is_undefined() || options.is_null() {
        BindingRenderOptions::default()
    } else {
        serde_wasm_bindgen::from_value(options).map_err(|error| JsError::new(&error.to_string()))?
    };
    let render_options = options.into_options()?;
    let map = responses(responses_json)?;
    let fetch = |url: &str| super::answer(&map, url);
    let page = crate::prepare_markdown_page_with_fetcher(markdown, &fetch, &render_options)
        .map_err(|error| JsError::new(&error.to_string()))?;
    serde_wasm_bindgen::to_value(&page).map_err(|error| JsError::new(&error.to_string()))
}

#[wasm_bindgen(js_name = resolveDefines)]
pub fn resolve(markdown: &str) -> Result<String, JsError> {
    crate::resolve_defines(markdown).map_err(|error| JsError::new(&error.to_string()))
}

#[wasm_bindgen(js_name = resolveDefinesWithResponses)]
pub fn resolve_with_responses(markdown: &str, responses_json: &str) -> Result<String, JsError> {
    let map = responses(responses_json)?;
    let fetch = |url: &str| super::answer(&map, url);
    crate::resolve_defines_with_fetcher(markdown, &fetch)
        .map_err(|error| JsError::new(&error.to_string()))
}
