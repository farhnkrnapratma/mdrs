use std::sync::OnceLock;

use serde::Serialize;

/// One attribute a directive accepts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AttributeSpec {
    /// The attribute name, lowercase.
    pub name: &'static str,
    /// Whether the directive needs it.
    pub required: bool,
    /// A Markdown description for hovers and completions.
    pub description: &'static str,
}

/// How a directive behaves in the analyzer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DirectiveKind {
    /// A block with a Markdown body, closed by `:::`.
    Container,
    /// `:::tabs` and `:::snippets`, which hold `::tab` blocks.
    TabGroup,
    /// `::tab`, closed by `::`.
    Tab,
    /// A single line without a body.
    Embed,
    /// A LaTeX body.
    Math,
    /// The footnote bibliography.
    References,
    /// The variable block.
    Define,
    /// `:::if`, `:::elif`, `:::else` and `:::endif`.
    Conditional,
    /// A body shown as written.
    Verbatim,
}

/// The description of one directive, for diagnostics, hovers and completions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DirectiveSpec {
    /// The directive name, lowercase.
    pub name: &'static str,
    /// How the analyzer treats it.
    pub kind: DirectiveKind,
    /// One or two sentences of Markdown.
    pub summary: String,
    /// The attributes it accepts.
    pub attributes: Vec<AttributeSpec>,
    /// An LSP snippet that follows the leading colons.
    pub snippet: &'static str,
    /// A link to the documentation page.
    pub docs: String,
}

const DOCS: &str =
    "https://github.com/farhnkrnapratma/idstead/blob/main/docs/08-mdrs/02-extensions";

const ICON: AttributeSpec = AttributeSpec {
    name: "icon",
    required: false,
    description: "A Lucide or Bootstrap Icons name in kebab-case. `rocket` prefers Lucide, `lucide-rocket` forces Lucide and `bi-github` forces Bootstrap Icons.",
};

fn attribute(name: &'static str, required: bool, description: &'static str) -> AttributeSpec {
    AttributeSpec {
        name,
        required,
        description,
    }
}

fn spec(
    name: &'static str,
    kind: DirectiveKind,
    summary: &str,
    attributes: Vec<AttributeSpec>,
    snippet: &'static str,
    page: &str,
) -> DirectiveSpec {
    DirectiveSpec {
        name,
        kind,
        summary: summary.to_owned(),
        attributes,
        snippet,
        docs: format!("{DOCS}/{page}"),
    }
}

fn callout(name: &'static str, label: &str, icon: &str, snippet: &'static str) -> DirectiveSpec {
    spec(
        name,
        DirectiveKind::Container,
        &format!("A \"{label}\" callout with the `{icon}` icon. The body is regular Markdown."),
        Vec::new(),
        snippet,
        "03-callouts.md",
    )
}

/// Every directive the language knows, in completion order.
#[must_use]
pub fn directives() -> &'static [DirectiveSpec] {
    static DIRECTIVES: OnceLock<Vec<DirectiveSpec>> = OnceLock::new();
    DIRECTIVES.get_or_init(|| {
        use DirectiveKind::{
            Conditional, Container, Define, Embed, Math, References, Tab, TabGroup, Verbatim,
        };
        vec![
            callout("note", "Note", "info", "note\n$0\n:::"),
            callout("tip", "Tip", "lightbulb", "tip\n$0\n:::"),
            callout("important", "Important", "message-square-warning", "important\n$0\n:::"),
            callout("warning", "Warning", "alert-triangle", "warning\n$0\n:::"),
            callout("caution", "Caution", "circle-alert", "caution\n$0\n:::"),
            spec(
                "callout",
                Container,
                "A callout with your own title and icon.",
                vec![attribute("title", true, "The callout heading."), ICON],
                "callout title=\"${1:Title}\"\n$0\n:::",
                "03-callouts.md",
            ),
            spec(
                "details",
                Container,
                "A collapsible section. The summary is the clickable title.",
                vec![attribute("summary", true, "The clickable title of the section.")],
                "details summary=\"${1:Summary}\"\n$0\n:::",
                "04-details.md",
            ),
            spec(
                "tabs",
                TabGroup,
                "A tab group. Each `::tab` … `::` inside it is one tab.",
                Vec::new(),
                "tabs\n::tab label=\"${1:First}\"\n$0\n::\n:::",
                "05-tabs-and-snippets.md",
            ),
            spec(
                "snippets",
                TabGroup,
                "A tab group for code samples. Groups that share a `key` switch together when a reader picks a tab.",
                vec![attribute(
                    "key",
                    false,
                    "Groups with the same key keep the same tab selected across the page.",
                )],
                "snippets key=\"${1:package-manager}\"\n::tab label=\"${2:npm}\"\n$0\n::\n:::",
                "05-tabs-and-snippets.md",
            ),
            spec(
                "tab",
                Tab,
                "One tab inside `:::tabs` or `:::snippets`, closed by a bare `::`.",
                vec![attribute("label", true, "The tab label."), ICON],
                "tab label=\"${1:Label}\"\n$0\n::",
                "05-tabs-and-snippets.md",
            ),
            spec(
                "steps",
                Container,
                "A numbered timeline. Write a list, or use `##`–`####` headings when a step needs several paragraphs.",
                Vec::new(),
                "steps\n1. $0\n:::",
                "06-steps.md",
            ),
            spec(
                "embed",
                Embed,
                "A single line that embeds a YouTube video or a CodePen in a 16:9 frame. It has no body and no closing `:::`. Other http(s) URLs become a plain link.",
                vec![attribute("url", true, "The YouTube or CodePen URL.")],
                "embed url=\"${1:https://youtu.be/}\"",
                "09-media-and-embeds.md",
            ),
            spec(
                "math",
                Math,
                "A display formula typeset by KaTeX. The body is LaTeX.",
                Vec::new(),
                "math\n$0\n:::",
                "10-math.md",
            ),
            spec(
                "references",
                References,
                "The bibliography for the document footnotes. Use at most one, without attributes, and leave a blank line before the closing `:::`.",
                Vec::new(),
                "references\n[^${1:1}]: $0\n\n:::",
                "12-references.md",
            ),
            spec(
                "define",
                Define,
                "Document variables, one `name: expression` per line or separated by commas. It must be the first thing in the document (after frontmatter) and switches on `${…}` interpolation.",
                Vec::new(),
                "define\n${1:name}: ${2:\"value\"}\n:::",
                "13-variables.md",
            ),
            spec(
                "if",
                Conditional,
                "Renders the following lines when the condition is `true`. Continue with `:::elif`, `:::else`, and close with `:::endif`.",
                Vec::new(),
                "if ${1:condition}\n$0\n:::endif",
                "16-conditionals.md",
            ),
            spec(
                "elif",
                Conditional,
                "Another branch of the open `:::if`, taken when its condition is `true`.",
                Vec::new(),
                "elif ${1:condition}",
                "16-conditionals.md",
            ),
            spec(
                "else",
                Conditional,
                "The last branch of the open `:::if`, taken when no condition is `true`.",
                Vec::new(),
                "else",
                "16-conditionals.md",
            ),
            spec(
                "endif",
                Conditional,
                "Closes the open `:::if`.",
                Vec::new(),
                "endif",
                "16-conditionals.md",
            ),
            spec(
                "verbatim",
                Verbatim,
                "Shows its body as written: no directives, variables or math. Use more colons than any `:::` line inside it, and close with the same number.",
                Vec::new(),
                "verbatim\n$0\n:::",
                "15-escaping.md",
            ),
        ]
    })
}

/// Looks a directive up by name, ignoring case.
#[must_use]
pub fn directive_spec(name: &str) -> Option<&'static DirectiveSpec> {
    let name = name.to_lowercase();
    directives().iter().find(|spec| spec.name == name)
}

/// Markdown for the keywords and built-ins of `${…}` expressions.
pub(super) fn keyword_docs(word: &str) -> Option<&'static str> {
    Some(match word {
        "if" => "`${if condition}` starts an inline conditional. Close it with `${endif}`.",
        "elif" => "`${elif condition}` adds a branch to the open `${if}`.",
        "else" => "`${else}` is the fallback branch of the open `${if}`.",
        "endif" => "`${endif}` closes the open `${if}`.",
        "get" => {
            "`get(url, path)` reads one string, number or boolean from a JSON API. The URL must be `https://`, and the path is jq-style with a leading dot, such as `.profile.name` or `.items[0][\"title\"]`."
        }
        "this" => "`this.name` reads an earlier entry inside `:::define`.",
        "true" => "The boolean `true`.",
        "false" => "The boolean `false`.",
        _ => return None,
    })
}
