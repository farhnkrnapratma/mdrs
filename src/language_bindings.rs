//! WebAssembly exports of the small `@mdrs/mdrs/language` module.
//!
//! Results cross the boundary as JSON text; `ts/language.ts` parses them into the shapes
//! `@mdrs/language-server` returned. Each call analyzes the text again, which takes well
//! under a millisecond for a typical document.

use serde::Serialize;
use wasm_bindgen::prelude::*;

use crate::language::{self, Analysis, Position};

fn json(value: &impl Serialize) -> String {
    // The result types serialize without fail; `null` only keeps the signature total.
    serde_json::to_string(value).unwrap_or_else(|_| "null".to_owned())
}

fn at(line: u32, character: u32) -> Position {
    Position { line, character }
}

fn analysis(text: &str) -> Analysis {
    language::analyze(text)
}

#[wasm_bindgen(js_name = analyze)]
#[must_use]
pub fn analyze(text: &str) -> String {
    json(&analysis(text))
}

#[wasm_bindgen(js_name = complete)]
#[must_use]
pub fn complete(text: &str, line: u32, character: u32) -> String {
    json(&language::complete(&analysis(text), at(line, character)))
}

#[wasm_bindgen(js_name = hover)]
#[must_use]
pub fn hover(text: &str, line: u32, character: u32) -> String {
    json(&language::hover(&analysis(text), at(line, character)))
}

#[wasm_bindgen(js_name = documentSymbols)]
#[must_use]
pub fn document_symbols(text: &str) -> String {
    json(&language::document_symbols(&analysis(text)))
}

#[wasm_bindgen(js_name = foldingRanges)]
#[must_use]
pub fn folding_ranges(text: &str) -> String {
    json(&language::folding_ranges(&analysis(text)))
}

#[wasm_bindgen(js_name = definition)]
#[must_use]
pub fn definition(text: &str, uri: &str, line: u32, character: u32) -> String {
    json(&language::definition(
        &analysis(text),
        uri,
        at(line, character),
    ))
}

#[wasm_bindgen(js_name = references)]
#[must_use]
pub fn references(
    text: &str,
    uri: &str,
    line: u32,
    character: u32,
    include_declaration: bool,
) -> String {
    json(&language::references(
        &analysis(text),
        uri,
        at(line, character),
        include_declaration,
    ))
}

#[wasm_bindgen(js_name = documentHighlights)]
#[must_use]
pub fn document_highlights(text: &str, line: u32, character: u32) -> String {
    json(&language::document_highlights(
        &analysis(text),
        at(line, character),
    ))
}

#[wasm_bindgen(js_name = directives)]
#[must_use]
pub fn directives() -> String {
    json(&language::directives())
}

#[wasm_bindgen(js_name = urlProblem)]
#[must_use]
pub fn url_problem(value: &str) -> Option<String> {
    language::url_problem(value)
}

#[wasm_bindgen(js_name = pathProblem)]
#[must_use]
pub fn path_problem(value: &str) -> Option<String> {
    language::path_problem(value)
}
