//! MDRS (Markdown Rich Syntax): a drop-in superset of Markdown.
//!
//! MDRS (Markdown Rich Syntax) rendering.

use std::path::Path;

mod blocks;
mod containers;
mod define;
pub use define::{DefineIssue, Fetcher, NoFetcher};
mod details;
mod frontmatter;
mod plain_text;
pub use frontmatter::{Frontmatter, ImportedPost, extract_frontmatter, import_post_document};
pub use plain_text::{decode_html_entities, markdown_to_plain_text};
mod diagrams;
mod footnotes;
mod literal;
mod markdown;
mod math;
mod placeholders;
mod references;
// Ratchet: modules free of indexing panics; the last area moves this to the workspace lints.
#[deny(clippy::indexing_slicing, clippy::string_slice)]
mod sanitize;
mod steps;

#[cfg(any(feature = "napi", feature = "wasm"))]
mod bindings;
#[cfg(feature = "wasm-sanitize")]
#[deny(clippy::indexing_slicing, clippy::string_slice)]
mod sanitize_bindings;

#[cfg(test)]
mod api_oracle_tests;
mod headings;
mod icons;
mod inline;
#[deny(clippy::indexing_slicing, clippy::string_slice)]
mod kernel;
#[cfg(feature = "language")]
pub mod language;
#[cfg(feature = "wasm-language")]
mod language_bindings;
#[cfg(test)]
mod oracle_tests;
#[cfg(test)]
mod scaling_tests;
/// The file extension used by MDRS documents, without the leading dot.
pub const FILE_EXTENSION: &str = "mdrs";

/// Maximum Markdown document size accepted by the renderer.
pub const MAX_DOCUMENT_LENGTH: usize = 500_000;

/// Maximum UTF-16 length of expanded definitions or rendered HTML.
pub const MAX_RENDERED_OUTPUT_LENGTH: usize = 2_000_000;

/// Rendering options shared by the public Rust API.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RenderOptions {
    /// URLs whose **origin** (`scheme://host:port`) matches an entry in this
    /// list are treated as internal links and will not receive the
    /// `target="_blank"` or `rel="noopener noreferrer"` attributes.
    ///
    /// Matching is origin-level only: the path component of each entry is
    /// ignored. `"https://example.com/docs"` and `"https://example.com/other"`
    /// both match any link whose origin is `https://example.com`.
    pub internal_origins: Vec<String>,
    /// How Mermaid diagrams are emitted. They are drawn to SVG by default.
    pub diagrams: Diagrams,
}

/// How the renderer emits Mermaid diagrams.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Diagrams {
    /// Draw each diagram to inline SVG with pelers. A diagram pelers cannot draw keeps its placeholder.
    #[default]
    Pelers,
    /// Emit a placeholder carrying the diagram source, for a browser-side renderer.
    Placeholder,
}

/// A rendered heading exposed to document navigation.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "wasm", derive(serde::Serialize))]
pub struct HeadingItem {
    pub id: String,
    /// The heading's content with entities decoded. It keeps `code`, `kbd`, `em`, `strong`,
    /// `sub` and `sup` tags, and decoding can turn escaped text back into markup, so it is not
    /// safe HTML: escape it, or pass it through [`sanitize_html`], before inserting it as HTML.
    pub text: String,
    pub level: u8,
}

/// Rendered HTML and its navigable headings.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "wasm", derive(serde::Serialize))]
pub struct PreparedMarkdownPage {
    pub html: String,
    pub headings: Vec<HeadingItem>,
}

/// An error returned while processing an MDRS document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenderError {
    DocumentTooLarge {
        actual: usize,
        maximum: usize,
    },
    /// The document breaks a structural rule, such as two `:::references` blocks.
    InvalidDocument(String),
}

impl std::fmt::Display for RenderError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DocumentTooLarge { actual, maximum } => write!(
                formatter,
                "Markdown document is too large ({actual} > {maximum})."
            ),
            Self::InvalidDocument(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for RenderError {}

/// Returns `true` when `path` ends in the `.mdrs` extension (case-insensitive).
pub fn is_mdrs_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case(FILE_EXTENSION))
}

/// Renders Markdown to sanitized HTML using the default options.
pub fn render_markdown(markdown: &str) -> Result<String, RenderError> {
    render_markdown_with_options(markdown, &RenderOptions::default())
}

/// Renders Markdown to sanitized HTML. `get()` calls in definitions fail.
pub fn render_markdown_with_options(
    markdown: &str,
    options: &RenderOptions,
) -> Result<String, RenderError> {
    render_markdown_with_fetcher(markdown, &NoFetcher, options)
}

/// Renders Markdown to sanitized HTML, answering `get(url, path)` calls with `fetcher`.
pub fn render_markdown_with_fetcher(
    markdown: &str,
    fetcher: &dyn Fetcher,
    options: &RenderOptions,
) -> Result<String, RenderError> {
    finish(html(markdown, fetcher, options)?, options)
}

fn document_body(markdown: &str) -> (String, usize) {
    let source = placeholders::strip_placeholder_chars(markdown);
    let start = source.len() - extract_frontmatter(&source).body.len();
    (source, start)
}

fn html(
    markdown: &str,
    fetcher: &dyn Fetcher,
    options: &RenderOptions,
) -> Result<String, RenderError> {
    Ok(sanitize::sanitize_html(&unsafe_html(
        markdown, fetcher, options,
    )?))
}

fn unsafe_html(
    markdown: &str,
    fetcher: &dyn Fetcher,
    options: &RenderOptions,
) -> Result<String, RenderError> {
    check_document_size(markdown)?;
    let fetcher = define::DocumentFetcher::new(fetcher);
    let (source, start) = document_body(markdown);
    let definitions = define::definitions(&source[start..], &fetcher);
    let mut blocks = placeholders::Store::default();
    let text = literal::extract(&definitions.body, &mut blocks);
    let text =
        define::resolve_conditionals(&text, &definitions.scope, &fetcher, definitions.interpolate);
    let mut tokens = placeholders::Store::default();
    let text = if definitions.interpolate {
        define::protect_interpolation(&text, &mut tokens)
    } else {
        text
    };
    let resolve =
        |text: &str| define::resolve_interpolation(text, &tokens, &definitions.scope, &fetcher);
    let (html, marker) =
        markdown::render(&text, &markdown::ResolvedOptions::new(options), &resolve)?;
    check_rendered_output_size(&html)?;
    let html = references::place(&markdown::restore_extensions(&html), marker.as_deref());
    let html = literal::restore(&html, &blocks);
    check_rendered_output_size(&html)?;
    Ok(html)
}

/// Renders a page, assigning MDRS-prefixed heading IDs and resolving local hash links.
pub fn prepare_markdown_page(
    markdown: &str,
    options: &RenderOptions,
) -> Result<PreparedMarkdownPage, RenderError> {
    prepare_markdown_page_with_fetcher(markdown, &NoFetcher, options)
}

/// Renders a page with heading navigation, answering `get(url, path)` calls with `fetcher`.
pub fn prepare_markdown_page_with_fetcher(
    markdown: &str,
    fetcher: &dyn Fetcher,
    options: &RenderOptions,
) -> Result<PreparedMarkdownPage, RenderError> {
    let html = headings::inject_heading_ids(&html(markdown, fetcher, options)?);
    let html = headings::prefix_hash_links(&html);
    let headings = headings::extract_headings(&html);
    let html = finish(html, options)?;
    Ok(PreparedMarkdownPage { html, headings })
}

fn finish(html: String, options: &RenderOptions) -> Result<String, RenderError> {
    let html = diagrams::draw(&html, options.diagrams);
    check_rendered_output_size(&html)?;
    Ok(html)
}

/// Resolves the `:::define` block, conditionals and `${…}` interpolation, returning Markdown.
pub fn resolve_defines(markdown: &str) -> Result<String, RenderError> {
    resolve_defines_with_fetcher(markdown, &NoFetcher)
}

/// Resolves definitions like [`resolve_defines`], answering `get(url, path)` calls with `fetcher`.
pub fn resolve_defines_with_fetcher(
    markdown: &str,
    fetcher: &dyn Fetcher,
) -> Result<String, RenderError> {
    check_document_size(markdown)?;
    let resolved = resolve(markdown, &define::DocumentFetcher::new(fetcher));
    check_rendered_output_size(&resolved)?;
    Ok(resolved)
}

/// Lists the `get()` URLs a document reaches, in order, asking `fetcher` for each.
///
/// Which URLs a document reads can depend on earlier responses, so a caller that
/// fetches asynchronously runs this until it reports no new URL, then renders with
/// the collected responses.
pub fn get_urls(markdown: &str, fetcher: &dyn Fetcher) -> Result<Vec<String>, RenderError> {
    check_document_size(markdown)?;
    let fetcher = define::DocumentFetcher::new(fetcher);
    resolve(markdown, &fetcher);
    Ok(fetcher.urls())
}

fn resolve(markdown: &str, fetcher: &define::DocumentFetcher<'_>) -> String {
    let (source, start) = document_body(markdown);
    let mut definitions = define::definitions(&source[start..], fetcher);
    if definitions.found {
        definitions.body = skip_blank_lines(&definitions.body).to_owned();
    }
    let mut blocks = placeholders::Store::default();
    let text = literal::protect(&definitions.body, &mut blocks);
    let mut text =
        define::resolve_conditionals(&text, &definitions.scope, fetcher, definitions.interpolate);
    if definitions.interpolate {
        let mut tokens = placeholders::Store::default();
        let protected = define::protect_interpolation(&text, &mut tokens);
        text = define::resolve_interpolation(&protected, &tokens, &definitions.scope, fetcher);
    }
    format!("{}{}", &source[..start], blocks.restore(&text))
}

fn skip_blank_lines(text: &str) -> &str {
    let mut rest = text;
    while let Some(at) = rest.find('\n') {
        let line = &rest[..at];
        if !line
            .strip_suffix('\r')
            .unwrap_or(line)
            .bytes()
            .all(|byte| byte == b' ' || byte == b'\t')
        {
            break;
        }
        rest = &rest[at + 1..];
    }
    rest
}

/// The version of the rendered output. It changes whenever the same document renders to
/// different HTML, so stored renders made by an older version can be rebuilt.
pub const RENDER_VERSION: u32 = 11;

/// Renders a document without the final sanitizing pass. Only use the result after
/// passing it through [`sanitize_html`] or when the input is fully trusted.
///
/// # Errors
///
/// Returns [`RenderError`] when the document or its output is too large, or breaks a
/// structural rule.
pub fn render_markdown_unsafe(
    markdown: &str,
    fetcher: &dyn Fetcher,
    options: &RenderOptions,
) -> Result<String, RenderError> {
    finish(unsafe_html(markdown, fetcher, options)?, options)
}

/// Cleans HTML down to the MDRS allowlist of tags, attributes, classes and URLs.
#[must_use]
pub fn sanitize_html(html: &str) -> String {
    sanitize::sanitize_html(html)
}

/// Returns the trimmed URL when it is safe to link to, or `None` for a script or other
/// unsafe scheme.
#[must_use]
pub fn sanitize_url(href: &str) -> Option<&str> {
    sanitize::sanitize_url(href)
}

/// Adds an `id` to every heading that has none, as `mdrs-` plus a slug of its text.
#[must_use]
pub fn inject_heading_ids(html: &str) -> String {
    headings::inject_heading_ids(html)
}

/// Lists the visible `h2`–`h6` headings that have an `id`, for a table of contents.
#[must_use]
pub fn extract_headings(html: &str) -> Vec<HeadingItem> {
    headings::extract_headings(html)
}

/// Points `#name` links at `#mdrs-name` when only the prefixed heading id exists.
#[must_use]
pub fn prefix_hash_links(html: &str) -> String {
    headings::prefix_hash_links(html)
}

/// Checks a `get()` URL: https, no credentials and a public host.
///
/// # Errors
///
/// Returns the reason the URL is refused.
pub fn check_get_url(value: &str) -> Result<String, String> {
    define::check_get_url(value)
}

/// The leading `:::define` block of a document body.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DefineBlock {
    /// The entries between `:::define` and `:::`, or `None` when there is no block.
    pub raw: Option<String>,
    /// The document after the block.
    pub body: String,
    /// Placement problems: an empty block or a second block.
    pub errors: Vec<DefineIssue>,
}

/// Splits the leading `:::define` block from a document body (after any frontmatter).
#[must_use]
pub fn extract_define_block(markdown: &str) -> DefineBlock {
    let (raw, body) = define::extract_define_block(markdown);
    let errors = define::placement_errors(raw.as_deref(), &body);
    DefineBlock { raw, body, errors }
}

#[expect(
    clippy::expect_used,
    reason = "a constant pattern; the define tests compile it"
)]
fn calls_get(text: &str) -> bool {
    static GET_CALL: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    GET_CALL
        .get_or_init(|| {
            regex::Regex::new(r"(?:^|[^A-Za-z0-9_$.])get[\s\x{FEFF}]*\(").expect("get() pattern")
        })
        .is_match(text)
}

/// Whether the document reads live data with `get()`, so its stored render goes stale.
#[must_use]
pub fn uses_live_data(markdown: &str) -> bool {
    let source = placeholders::strip_placeholder_chars(markdown);
    let (raw, rest) = define::extract_define_block(extract_frontmatter(&source).body);
    if define::condition_sources(&rest)
        .iter()
        .any(|source| calls_get(source))
    {
        return true;
    }
    if !define::has_define_entries(raw.as_deref()) {
        return false;
    }
    calls_get(raw.as_deref().unwrap_or_default()) || calls_get(&rest)
}

/// Checks a document before it is saved: frontmatter, the `:::define` block, every
/// conditional branch, every interpolation and the references block. An empty list
/// means the document is valid.
#[must_use]
pub fn validate_define_for_save(markdown: &str, fetcher: &dyn Fetcher) -> Vec<DefineIssue> {
    validate(markdown, &define::DocumentFetcher::new(fetcher))
}

/// Lists the `get()` URLs that [`validate_define_for_save`] reaches with the given fetcher,
/// in order. Validation checks every branch, so this can list more than [`get_urls`].
#[must_use]
pub fn get_validation_urls(markdown: &str, fetcher: &dyn Fetcher) -> Vec<String> {
    let fetcher = define::DocumentFetcher::new(fetcher);
    validate(markdown, &fetcher);
    fetcher.urls()
}

fn validate(markdown: &str, fetcher: &define::DocumentFetcher<'_>) -> Vec<DefineIssue> {
    if check_document_size(markdown).is_err() {
        return vec![DefineIssue::new(
            "Markdown document is too large to render.".to_owned(),
            None,
        )];
    }
    let frontmatter = extract_frontmatter(markdown);
    let mut errors: Vec<DefineIssue> = frontmatter
        .error
        .map(|message| DefineIssue::new(message, None))
        .into_iter()
        .collect();
    let (raw, body) = define::extract_define_block(frontmatter.body);
    errors.extend(define::placement_errors(raw.as_deref(), &body));
    let (scope, define_errors) = match raw.as_deref().filter(|raw| !raw.is_empty()) {
        Some(raw) => define::evaluate_define_block(raw, fetcher),
        None => Default::default(),
    };
    errors.extend(define_errors);
    let interpolate = define::has_define_entries(raw.as_deref());
    let (branches, conditional_errors) =
        define::check_conditionals(&body, &scope, fetcher, interpolate, true);
    let issue = |message| DefineIssue::new(message, None);
    errors.extend(conditional_errors.into_iter().map(issue));
    if interpolate && !branches.is_empty() {
        let found = define::check_interpolations(&branches, &scope, fetcher);
        errors.extend(found.into_iter().map(issue));
    }
    if let Err(RenderError::InvalidDocument(message)) = references::extract(&body) {
        errors.push(issue(message));
    }
    errors
}

fn check_document_size(markdown: &str) -> Result<(), RenderError> {
    let actual = markdown.encode_utf16().count();
    if actual > MAX_DOCUMENT_LENGTH {
        return Err(RenderError::DocumentTooLarge {
            actual,
            maximum: MAX_DOCUMENT_LENGTH,
        });
    }
    Ok(())
}

pub(crate) fn check_rendered_output_size(output: &str) -> Result<(), RenderError> {
    let actual = output.encode_utf16().count();
    if actual > MAX_RENDERED_OUTPUT_LENGTH {
        return Err(RenderError::DocumentTooLarge {
            actual,
            maximum: MAX_RENDERED_OUTPUT_LENGTH,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_mdrs_paths() {
        assert!(is_mdrs_path(Path::new("docs/intro.mdrs")));
        assert!(is_mdrs_path(Path::new("INTRO.MDRS")));
        assert!(!is_mdrs_path(Path::new("intro.md")));
        assert!(!is_mdrs_path(Path::new("mdrs")));
    }

    #[test]
    fn renders_and_sanitizes_markdown() {
        let html = render_markdown("# Hello\n\nA **rich** document.").unwrap();
        assert!(html.contains("<h1>Hello</h1>"));
        assert!(html.contains("<strong>rich</strong>"));
    }

    #[test]
    fn removes_frontmatter_and_define_blocks_before_rendering() {
        let source = "---\ntitle: Example\n---\n:::define\nname: Ada\n:::\n\nHello.";
        let html = render_markdown(source).unwrap();
        assert!(!html.contains("title: Example"));
        assert!(!html.contains("name: Ada"));
        assert!(html.contains("Hello."));
    }

    #[test]
    fn reports_deeply_nested_expressions_instead_of_overflowing() {
        let deep = format!("{}1{}", "(".repeat(100_000), ")".repeat(100_000));
        for source in [
            format!(":::define\nx: {deep}\n:::\n\n${{x}}\n"),
            format!(":::define\nok: 1\n:::\n\n:::if {deep}\nyes\n:::endif\n"),
        ] {
            assert!(render_markdown(&source).is_ok());
            let issues = validate(&source, &define::DocumentFetcher::new(&NoFetcher));
            assert!(
                issues
                    .iter()
                    .any(|issue| issue.message.contains("nest at most 64 levels deep")),
                "{issues:?}"
            );
        }
    }

    #[test]
    fn rejects_documents_over_the_size_limit() {
        let source = "x".repeat(MAX_DOCUMENT_LENGTH + 1);
        assert!(matches!(
            render_markdown(&source),
            Err(RenderError::DocumentTooLarge { .. })
        ));
    }

    fn data(url: &str) -> Result<serde_json::Value, String> {
        match url {
            "https://api.example/author" => Ok(serde_json::json!({
                "profile": { "name": "Ada" },
                "posts": 2,
                "title": "Data page",
            })),
            "https://api.example/huge" => {
                Ok(serde_json::json!({ "value": "x".repeat(MAX_RENDERED_OUTPUT_LENGTH + 1) }))
            }
            _ => Err(format!("No fixture for {url}")),
        }
    }

    #[test]
    fn rejects_expanded_define_output_over_the_size_limit() {
        let source = ":::define\nvalue: get('https://api.example/huge', '.value')\n:::\n\n${value}";
        let result = render_markdown_with_fetcher(source, &data, &RenderOptions::default());
        assert!(
            matches!(result, Err(RenderError::DocumentTooLarge { maximum, .. }) if maximum == MAX_RENDERED_OUTPUT_LENGTH),
            "{result:?}"
        );
        assert!(resolve_defines_with_fetcher(source, &data).is_err());
        let unknown = ":::define\nx: 1\n:::\n${get('https://api.example/none', '.a')}";
        assert!(
            resolve_defines_with_fetcher(unknown, &data)
                .unwrap()
                .contains("No fixture for https://api.example/none")
        );
    }

    #[test]
    fn rejects_katex_output_over_the_size_limit() {
        let source = "$$x^2$$ ".repeat(10_000);
        assert!(matches!(
            render_markdown(&source),
            Err(RenderError::DocumentTooLarge { maximum, .. }) if maximum == MAX_RENDERED_OUTPUT_LENGTH
        ));
    }

    #[test]
    fn renders_data_backed_defines_expressions_and_conditionals() {
        let source = r#":::define
site: "MDRS"
features: ["math", "charts"]
greeting: "Welcome to " + this.site
stable: true
:::

${greeting}: ${features.length} features.
${if stable}stable${else}preview${endif}.
${features[1]}.
"#;
        let html = render_markdown(source).unwrap();
        assert!(html.contains("Welcome to MDRS: 2 features."));
        assert!(html.contains("stable."));
        assert!(html.contains("charts."));
    }

    #[test]
    fn resolves_api_data_and_renders_browser_extension_markers() {
        let source = r#":::define
author: get('https://api.example/author', '.profile.name')
posts: get('https://api.example/author', '.posts')
:::

${author} has ${posts} posts.

:::math
x^2 + 1
:::

```mermaid
flowchart LR
A --> B
```

```chart
type: bar
```

:::embed url="https://youtu.be/abc123"

See the source[^spec].

:::references
[^spec]: The MDRS reference.
:::
"#;
        let html = render_markdown_with_fetcher(source, &data, &RenderOptions::default()).unwrap();
        assert!(html.contains("Ada has 2 posts."));
        assert!(html.contains("mdrs-math--block"));
        assert!(html.contains("mdrs-mermaid"));
        assert!(html.contains("mdrs-chart"));
        assert!(html.contains("mdrs-embed"));
        assert!(html.contains("mdrs-references"));
        assert!(!html.contains("REFERENCESPLACEMENT"));
    }

    #[test]
    fn renders_extended_tasks_icons_and_literal_source() {
        let source = r#"- [*] In progress
- [/] Failed

:::callout title="Build" icon="rocket"
Keep this source visible: ${not_interpolated}
:::

::::literal
:::tip
${literal}
:::
::::
"#;
        let html = render_markdown(source).unwrap();
        assert!(html.contains("mdrs-task--in-progress"));
        assert!(html.contains("mdrs-task--failed"));
        assert!(html.contains("mdrs-task-content"));
        assert!(html.contains("mdrs-icon-rocket"));
        assert!(
            html.contains("<pre>:::tip\n${literal}\n:::</pre>"),
            "{html}"
        );
    }

    #[test]
    fn renders_checked_and_nested_task_states() {
        let html = render_markdown("- [x] Done\n- [ ] Todo\n  - [*] Active\n").unwrap();
        assert!(html.contains("mdrs-task--done"));
        assert!(html.contains("mdrs-task--todo"));
        assert!(html.contains("mdrs-task--in-progress"));
        assert!(html.contains("<svg"));
        assert!(html.contains("mdrs-task-content"));
    }

    #[test]
    fn keeps_bracketed_quote_markers_as_text() {
        let html = render_markdown("> [!NOTE]\n> hello\n").unwrap();
        assert!(html.contains("<blockquote>"));
        assert!(html.contains("[!NOTE]"));
        assert!(!html.contains("mdrs-alert"));
    }

    #[test]
    fn renders_task_states_after_a_warning_callout() {
        let html =
            render_markdown(":::warning\nCareful.\n:::\n\n- [x] Done\n- [*] Active\n- [?] Asked\n")
                .unwrap();
        assert!(html.contains("mdrs-alert--warning"));
        assert!(html.contains("mdrs-task--done"));
        assert!(html.contains("mdrs-task--in-progress"));
        assert!(html.contains("mdrs-task--question"));
        assert!(!html.contains("[*]"));
    }

    #[test]
    fn preserves_diagram_sources_for_browser_renderers() {
        let html =
            render_markdown("```mermaid\nflowchart LR\nA --> B\n```\n\n```chart\ntype: bar\n```")
                .unwrap();
        assert!(html.contains("mdrs-mermaid-display"));
        assert!(
            html.contains("data-mdrs-source=\"flowchart%20LR%0AA%20--%3E%20B\""),
            "{html}"
        );
        assert!(html.contains("data-mdrs-chart=\"type%3A%20bar\""));
        assert!(html.contains("mdrs-chart-loading"));
    }

    #[test]
    fn renders_inline_and_block_math_with_katex() {
        let html = render_markdown("Inline $$x^2$$.\n\n:::math\n\\frac{1}{2}\n:::").unwrap();
        assert!(html.contains("mdrs-math mdrs-math--block"));
        assert!(html.contains("class=\"katex\""));
        assert!(html.contains("katex-display"));
        assert!(!html.contains("class=\"math math-display\""));
    }

    #[test]
    fn strips_script_content_from_raw_html() {
        let html = render_markdown("<script>alert(1)</script><p>safe</p>").unwrap();
        assert!(!html.contains("alert(1)"));
        assert!(html.contains("safe"));
    }

    #[test]
    fn preserves_generated_mdrs_container_markup() {
        let html = render_markdown(":::note\nA note.\n:::").unwrap();
        assert!(html.contains("mdrs-alert--note"));
        assert!(html.contains("A note."));
    }

    #[test]
    fn draws_mermaid_with_pelers_unless_asked_for_placeholders() {
        let source = "## Flow\n\n```mermaid\nflowchart LR\n  A[Start] --> B\n```\n";
        let html = render_markdown(source).unwrap();
        assert!(html.contains("mdrs-mermaid--static"), "{html}");
        assert!(html.contains("<svg"));
        let page = prepare_markdown_page(source, &RenderOptions::default()).unwrap();
        assert!(page.html.contains("<svg"));
        assert_eq!(page.headings.len(), 1);
        assert!(
            render_markdown_with_fetcher(source, &data, &RenderOptions::default())
                .unwrap()
                .contains("<svg")
        );
        let placeholders = RenderOptions {
            diagrams: Diagrams::Placeholder,
            ..RenderOptions::default()
        };
        let html = render_markdown_with_options(source, &placeholders).unwrap();
        assert!(html.contains("Rendering diagram"));
        assert!(!html.contains("<svg"));
        let page = prepare_markdown_page_with_fetcher(source, &data, &placeholders).unwrap();
        assert!(!page.html.contains("<svg"));
    }

    #[test]
    fn marks_external_links_but_not_internal_origins() {
        let options = RenderOptions {
            internal_origins: vec!["https://internal.example/docs".to_owned()],
            ..RenderOptions::default()
        };
        let html = render_markdown_with_options(
            "[external](https://outside.example/page) [internal](https://internal.example/page)",
            &options,
        )
        .unwrap();
        assert!(html.contains("target=\"_blank\""), "{html}");
        assert!(html.contains("mdrs-external-link"), "{html}");
        assert_eq!(html.matches("target=\"_blank\"").count(), 1);
    }

    #[test]
    fn prepares_heading_navigation_and_local_links() {
        let page = prepare_markdown_page(
            "# Title\n\n## Getting Started\n\n[Jump](#getting-started)",
            &RenderOptions::default(),
        )
        .unwrap();
        assert!(page.html.contains("id=\"mdrs-title\""));
        assert!(page.html.contains("id=\"mdrs-getting-started\""));
        assert!(page.html.contains("href=\"#mdrs-getting-started\""));
        assert_eq!(page.headings.len(), 1);
        assert_eq!(page.headings[0].text, "Getting Started");
    }

    #[test]
    fn describes_every_error() {
        assert_eq!(
            RenderError::DocumentTooLarge {
                actual: 2,
                maximum: 1
            }
            .to_string(),
            "Markdown document is too large (2 > 1)."
        );
    }

    #[test]
    fn evaluates_conditionals_without_data() {
        assert_eq!(
            resolve_defines(":::define\n:::\na ${if true}b${endif} d").unwrap(),
            "a ${if true}b${endif} d"
        );
        assert_eq!(
            render_markdown(":::if true\nYes\n:::endif\n").unwrap(),
            "<p>Yes</p>\n"
        );
        let source =
            ":::define\nstable: false\n:::\n\n:::if !stable\nPreview\n:::else\nStable\n:::endif\n";
        assert_eq!(render_markdown(source).unwrap(), "<p>Preview</p>\n");
        assert_eq!(
            resolve_defines(":::define\nflag: true\n:::\na ${if flag}b${else}c${endif} d").unwrap(),
            "a b d"
        );
        assert_eq!(
            resolve_defines("a ${if true}b${endif} d").unwrap(),
            "a ${if true}b${endif} d"
        );
    }

    #[test]
    fn resolves_definitions() {
        let source = "---\nt: 1\n---\n:::define\nname: 'MDRS'\ncount: get('https://api.example/author', '.posts')\n:::\n\n \n${name} ${count}\n:::literal\n${name}\n:::";
        assert_eq!(
            resolve_defines_with_fetcher(source, &data).unwrap(),
            "---\nt: 1\n---\nMDRS 2\n:::literal\n${name}\n:::"
        );
        assert_eq!(
            resolve_defines(":::define\nn: get('https://api.example/author', '.posts')\n:::\n${n}").unwrap(),
            "<span class=\"mdrs-define-error\" title=\"&#39;n&#39; is undefined\">[define error]</span>".replace("&#39;", "'")
        );
        assert_eq!(
            resolve_defines(":::define\n// none\n:::\n\n${x}").unwrap(),
            "${x}"
        );
        assert_eq!(resolve_defines("plain ${x}").unwrap(), "plain ${x}");
        let oversized = "x".repeat(MAX_DOCUMENT_LENGTH + 1);
        assert!(resolve_defines(&oversized).is_err());
        assert_eq!(skip_blank_lines(" \t\r\n\nx\n"), "x\n");
        assert_eq!(skip_blank_lines("\n \n"), " \n".get(2..).unwrap());
    }

    #[test]
    fn renders_the_retired_verbatim_name_as_plain_text() {
        assert_eq!(
            render_markdown(":::verbatim\n<b>${x}</b>\n:::").unwrap(),
            "<p>:::verbatim\n<b>${x}</b>\n:::</p>\n"
        );
        assert_eq!(
            render_markdown(":::literal\n<b>${x}</b>\n:::").unwrap(),
            "<pre>&lt;b&gt;${x}&lt;/b&gt;</pre>\n"
        );
    }

    #[test]
    fn interpolates_inside_math_and_restores_literal() {
        let html =
            render_markdown(":::define\nn: 2\n:::\n\n$$x^${n}$$\n\n:::literal\n<b>\n:::").unwrap();
        assert!(html.contains("katex"), "{html}");
        assert!(!html.contains("INTERPOLATION"), "{html}");
        assert!(html.contains("<pre>&lt;b&gt;</pre>"), "{html}");
    }

    #[test]
    fn lists_get_urls_including_dependent_ones() {
        let source = ":::define\nname: get('https://api.example/author', '.profile.name')\n:::\n:::if name == 'Ada'\n${get('https://api.example/' + 'none', '.a')}\n:::endif\n${get('http://local', '.a')}";
        assert_eq!(
            get_urls(source, &data).unwrap(),
            ["https://api.example/author", "https://api.example/none"]
        );
        assert_eq!(
            get_urls(source, &NoFetcher).unwrap(),
            ["https://api.example/author"]
        );
        assert!(get_urls(&"x".repeat(MAX_DOCUMENT_LENGTH + 1), &NoFetcher).is_err());
    }

    #[test]
    fn rejects_broken_references_blocks() {
        let result = render_markdown(":::references\n[^a]: A\n:::\n:::references\n:::");
        assert_eq!(
            result,
            Err(RenderError::InvalidDocument(
                "Use only one references block per document.".to_owned()
            ))
        );
    }

    #[test]
    fn prepares_pages_with_a_fetcher() {
        let page = prepare_markdown_page_with_fetcher(
            ":::define\nt: get('https://api.example/author', '.title')\n:::\n\n## ${t}\n\n[go](#data-page)",
            &data,
            &RenderOptions::default(),
        )
        .unwrap();
        assert!(page.html.contains("id=\"mdrs-data-page\""));
        assert!(page.html.contains("href=\"#mdrs-data-page\""));
        assert_eq!(page.headings[0].text, "Data page");
    }

    #[test]
    fn exposes_the_page_and_validation_helpers() {
        let html = inject_heading_ids("<h2>A b</h2><a href=\"#a-b\">x</a>");
        assert!(html.contains("id=\"mdrs-a-b\""));
        assert!(prefix_hash_links(&html).contains("href=\"#mdrs-a-b\""));
        assert_eq!(extract_headings(&html)[0].text, "A b");
        let block = extract_define_block(":::define\n:::\nBody");
        assert_eq!(
            (
                block.raw.as_deref(),
                block.body.as_str(),
                block.errors.len()
            ),
            (Some(""), "Body", 1)
        );
        let branch =
            ":::define\na: 1\n:::\n:::if false\n${get('https://x.example/', '.a')}\n:::endif";
        assert_eq!(
            get_validation_urls(branch, &NoFetcher),
            ["https://x.example/"]
        );
        let large = "a".repeat(MAX_DOCUMENT_LENGTH + 1);
        assert!(get_validation_urls(&large, &NoFetcher).is_empty());
        assert_eq!(
            validate_define_for_save(&large, &NoFetcher)[0].message,
            "Markdown document is too large to render."
        );
    }
}
