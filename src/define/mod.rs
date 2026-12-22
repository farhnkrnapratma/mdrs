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
pub(crate) use block::{
    evaluate_define_block, extract_define_block, has_define_entries, placement_errors,
};
pub(crate) use conditionals::{
    resolve as resolve_conditionals, resolve_checked as check_conditionals,
    sources as condition_sources,
};
use evaluate::Scope;
pub(crate) use fetcher::DocumentFetcher;
pub(crate) use fetcher::check_get_url;
pub use fetcher::{Fetcher, NoFetcher};
pub(crate) use interpolation::check_body as check_interpolations;
pub(crate) use interpolation::{
    INTERPOLATION, protect as protect_interpolation, resolve as resolve_interpolation,
};
pub(crate) use values::js_number;
#[cfg(feature = "language")]
pub(crate) use {
    ast::{Expr, Part},
    identifiers::is_valid_identifier,
    lexer::{Kind, Token, tokenize},
    parser::Parser,
};

/// A problem found while checking a document's `:::define` block, conditionals or
/// interpolations, as `validate_define_for_save` reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefineIssue {
    /// What is wrong, in the words the TypeScript engine uses.
    pub message: String,
    /// The `:::define` entry the problem belongs to, when there is one.
    pub key: Option<String>,
}

impl DefineIssue {
    pub(crate) fn new(message: String, key: Option<String>) -> Self {
        Self { message, key }
    }
}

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
        Some(raw) if interpolate => evaluate_define_block(&raw, fetcher).0,
        _ => Scope::default(),
    };
    Definitions {
        body,
        scope,
        interpolate,
        found,
    }
}
