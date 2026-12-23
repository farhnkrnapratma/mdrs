//! Editor analysis of MDRS documents: diagnostics, completions, hovers and navigation.
//!
//! This is the engine behind `mdrs-language-server` and `@mdrs/core/language`. Positions
//! are zero-based lines and UTF-16 columns, as in the Language Server Protocol, and every
//! result serializes to the JSON shape the LSP uses.

mod analyzer;
mod completion;
mod directives;
mod hover;
mod scan;
mod structure;

use serde::Serialize;

pub use analyzer::{MAX_DEPTH, MAX_INLINE_DEPTH, analyze, path_problem, url_problem};
pub use completion::complete;
pub use directives::{AttributeSpec, DirectiveKind, DirectiveSpec, directive_spec, directives};
pub use hover::hover;
pub use structure::{
    definition, document_highlights, document_symbols, folding_ranges, references,
};

/// A zero-based line and UTF-16 column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Position {
    /// The line, from 0.
    pub line: u32,
    /// The UTF-16 column, from 0.
    pub character: u32,
}

/// A span between two positions; the end is exclusive.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Range {
    /// Where it starts.
    pub start: Position,
    /// Where it ends.
    pub end: Position,
}

impl Range {
    pub(crate) fn line(line: u32, start: u32, end: u32) -> Self {
        Self {
            start: Position {
                line,
                character: start,
            },
            end: Position {
                line,
                character: end,
            },
        }
    }

    /// Whether the position falls inside the range, both ends included.
    #[must_use]
    pub fn contains(&self, position: Position) -> bool {
        self.start <= position && position <= self.end
    }
}

/// How serious a diagnostic is, numbered as in the LSP.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    /// The document does not render as intended.
    Error = 1,
    /// Probably a mistake.
    Warning = 2,
    /// Worth knowing.
    Information = 3,
    /// A quiet suggestion.
    Hint = 4,
}

impl Serialize for Severity {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(*self as u8)
    }
}

/// One problem found in a document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    /// Where it is.
    pub range: Range,
    /// What is wrong, as a sentence.
    pub message: String,
    /// How serious it is.
    pub severity: Severity,
    /// Always `mdrs`.
    pub source: &'static str,
}

/// A `key="value"` attribute on a directive line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttributeNode {
    /// The name, lowercase.
    pub name: String,
    /// The value with `\"` and `\\` unescaped.
    pub value: String,
    /// Where the name is.
    pub name_range: Range,
    /// Where the value is, without the quotes.
    pub value_range: Range,
}

/// A directive block and the blocks nested in it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectiveNode {
    /// The name, lowercase.
    pub name: String,
    /// The directive's description, unless the name is unknown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spec: Option<&'static DirectiveSpec>,
    /// The line it opens on.
    pub line: u32,
    /// How many colons open it.
    pub colons: u32,
    /// The colons and the name.
    pub name_range: Range,
    /// Its attributes, in order.
    pub attributes: Vec<AttributeNode>,
    /// The line that closes it, when it is closed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub close_line: Option<u32>,
    /// The directives inside it.
    pub children: Vec<DirectiveNode>,
}

/// One `name: expression` entry of `:::define`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DefineEntry {
    /// The variable name.
    pub name: String,
    /// Where the name is.
    pub key_range: Range,
    /// The expression as written, trimmed.
    pub value_text: String,
    /// Where the expression is.
    pub value_range: Range,
}

/// The `:::define` block.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DefineBlock {
    /// The `:::define` line.
    pub open_line: u32,
    /// The closing `:::` line, when it is closed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub close_line: Option<u32>,
    /// Its entries, in order.
    pub entries: Vec<DefineEntry>,
}

/// A `:::if` block.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConditionalBlock {
    /// The `:::if`, `:::elif` and `:::else` lines.
    pub lines: Vec<u32>,
    /// The `:::endif` line, when it is closed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub close_line: Option<u32>,
}

/// An ATX heading.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Heading {
    /// 1 to 6.
    pub level: u32,
    /// The text without the `#` marks.
    pub text: String,
    /// Its line.
    pub line: u32,
    /// The whole line.
    pub range: Range,
}

/// A use of a variable.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VariableRef {
    /// The variable name.
    pub name: String,
    /// Where it is.
    pub range: Range,
}

/// A span of whole lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct LineSpan {
    /// The first line.
    pub start: u32,
    /// The last line.
    pub end: u32,
}

/// Everything the analyzer found in a document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Analysis {
    /// The document split at line breaks.
    pub lines: Vec<String>,
    /// The YAML frontmatter, fences included.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frontmatter: Option<LineSpan>,
    /// The `:::define` block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub define: Option<DefineBlock>,
    /// The top-level directives.
    pub directives: Vec<DirectiveNode>,
    /// The `:::if` blocks.
    pub conditionals: Vec<ConditionalBlock>,
    /// The headings, in order.
    pub headings: Vec<Heading>,
    /// The closed fenced code blocks.
    pub fences: Vec<LineSpan>,
    /// Every use of a variable.
    pub variable_refs: Vec<VariableRef>,
    /// The problems found.
    pub diagnostics: Vec<Diagnostic>,
}

fn len16(text: &str) -> u32 {
    u32::try_from(text.encode_utf16().count()).unwrap_or(u32::MAX)
}

/// The UTF-16 column of a byte offset.
fn col(text: &str, byte: usize) -> u32 {
    len16(&text[..byte])
}

/// `text.slice(from, to)` in UTF-16 units, as JavaScript does it.
fn slice16(text: &str, from: u32, to: u32) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    let to = (to as usize).min(units.len());
    let from = (from as usize).min(to);
    String::from_utf16_lossy(&units[from..to])
}

fn is_js_space(ch: char) -> bool {
    crate::define::is_js_space(ch)
}

fn js_trim(text: &str) -> &str {
    text.trim_matches(is_js_space)
}

#[cfg(test)]
mod tests;
