mod ast;
mod block;
mod conditionals;
mod evaluate;
mod fetcher;
mod identifiers;
mod interpolation;
mod lexer;
mod parser;
mod values;

pub(crate) use block::is_js_space;
use block::{evaluate_define_block, extract_define_block, has_define_entries};
pub(crate) use conditionals::resolve as resolve_conditionals;
use evaluate::Scope;
pub(crate) use fetcher::DocumentFetcher;
pub use fetcher::{Fetcher, NoFetcher};
pub(crate) use interpolation::{
    INTERPOLATION, protect as protect_interpolation, resolve as resolve_interpolation,
};

pub(crate) struct Definitions {
    pub(crate) body: String,
    pub(crate) scope: Scope,
    pub(crate) interpolate: bool,
    pub(crate) found: bool,
}

pub(crate) fn definitions(markdown: &str, fetcher: &DocumentFetcher<'_>) -> Definitions {
    let (raw, body) = extract_define_block(markdown);
    let found = raw.is_some();
    let interpolate = has_define_entries(raw.as_deref());
    let scope = match raw {
        Some(raw) if interpolate => evaluate_define_block(&raw, fetcher),
        _ => Scope::default(),
    };
    Definitions {
        body,
        scope,
        interpolate,
        found,
    }
}
