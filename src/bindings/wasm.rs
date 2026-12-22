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

fn options(value: JsValue) -> Result<RenderOptions, JsError> {
    let options: BindingRenderOptions = if value.is_undefined() || value.is_null() {
        BindingRenderOptions::default()
    } else {
        serde_wasm_bindgen::from_value(value).map_err(|error| JsError::new(&error.to_string()))?
    };
    options.into_options()
}

#[wasm_bindgen(js_name = renderMarkdownUnsafe)]
pub fn render_unsafe(markdown: &str, options: JsValue) -> Result<String, JsError> {
    super::render_unsafe(markdown, None, &self::options(options)?)
        .map_err(|error| JsError::new(&error))
}

#[wasm_bindgen(js_name = renderMarkdownUnsafeWithResponses)]
pub fn render_unsafe_with_responses(
    markdown: &str,
    responses_json: &str,
    options: JsValue,
) -> Result<String, JsError> {
    super::render_unsafe(markdown, Some(responses_json), &self::options(options)?)
        .map_err(|error| JsError::new(&error))
}

#[wasm_bindgen(js_name = getValidationUrls)]
pub fn validation_urls(markdown: &str, responses_json: &str) -> Result<Vec<String>, JsError> {
    super::validation_urls(markdown, Some(responses_json)).map_err(|error| JsError::new(&error))
}

#[wasm_bindgen(js_name = validateDefineForSaveWithResponses)]
pub fn validation_with_responses(markdown: &str, responses_json: &str) -> Result<String, JsError> {
    super::validation_json(markdown, Some(responses_json)).map_err(|error| JsError::new(&error))
}

#[wasm_bindgen(js_name = sanitizeHtml)]
pub fn sanitize_html(html: &str) -> String {
    crate::sanitize_html(html)
}

#[wasm_bindgen(js_name = sanitizeUrl)]
pub fn sanitize_url(href: &str) -> Option<String> {
    crate::sanitize_url(href).map(str::to_owned)
}

#[wasm_bindgen(js_name = decodeHtmlEntities)]
pub fn decode_entities(text: &str) -> String {
    crate::decode_html_entities(text)
}

#[wasm_bindgen(js_name = markdownToPlainText)]
pub fn plain_text(markdown: &str) -> String {
    crate::markdown_to_plain_text(markdown)
}

#[wasm_bindgen(js_name = usesLiveData)]
pub fn live_data(markdown: &str) -> bool {
    crate::uses_live_data(markdown)
}

#[wasm_bindgen(js_name = checkGetUrl)]
pub fn get_url(value: &str) -> Result<String, JsError> {
    crate::check_get_url(value).map_err(|error| JsError::new(&error))
}

#[wasm_bindgen(js_name = injectHeadingIds)]
pub fn heading_ids(html: &str) -> String {
    crate::inject_heading_ids(html)
}

#[wasm_bindgen(js_name = prefixHashLinks)]
pub fn hash_links(html: &str) -> String {
    crate::prefix_hash_links(html)
}

#[wasm_bindgen(js_name = extractHeadingsJson)]
pub fn headings(html: &str) -> String {
    super::headings_json(html)
}

#[wasm_bindgen(js_name = extractFrontmatterJson)]
pub fn frontmatter(markdown: &str) -> String {
    super::frontmatter_json(markdown)
}

#[wasm_bindgen(js_name = importPostDocumentJson)]
pub fn imported(text: &str) -> String {
    super::imported_json(text)
}

#[wasm_bindgen(js_name = extractDefineBlockJson)]
pub fn define_block(markdown: &str) -> String {
    super::define_block_json(markdown)
}
