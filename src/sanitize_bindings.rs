//! WebAssembly exports shared by the full module and the small `@mdrs/core/sanitize` module.

use wasm_bindgen::prelude::*;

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
