//! MDRS (Markdown Rich Syntax): a drop-in superset of Markdown.
//!
//! MDRS (Markdown Rich Syntax) rendering.

use std::path::Path;

mod blocks;
mod containers;
mod define;
pub use define::{Fetcher, NoFetcher};
mod details;
mod diagrams;
mod footnotes;
mod markdown;
mod math;
mod placeholders;
mod references;
mod sanitize;
mod steps;
mod verbatim;

#[cfg(any(feature = "napi", feature = "wasm"))]
mod bindings;

mod headings;
mod icons;
mod inline;
#[cfg(test)]
mod oracle_tests;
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
    let start = markdown::frontmatter_length(&source);
    (source, start)
}

fn html(
    markdown: &str,
    fetcher: &dyn Fetcher,
    options: &RenderOptions,
) -> Result<String, RenderError> {
    check_document_size(markdown)?;
    let fetcher = define::DocumentFetcher::new(fetcher);
    let (source, start) = document_body(markdown);
    let definitions = define::definitions(&source[start..], &fetcher);
    let mut blocks = placeholders::Store::default();
    let text = verbatim::extract(&definitions.body, &mut blocks);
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
    let html = verbatim::restore(&html, &blocks);
    check_rendered_output_size(&html)?;
    Ok(sanitize::sanitize_html(&html))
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
    let text = verbatim::protect(&definitions.body, &mut blocks);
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
    fn renders_extended_tasks_icons_and_verbatim_source() {
        let source = r#"- [*] In progress
- [/] Failed

:::callout title="Build" icon="rocket"
Keep this source visible: ${not_interpolated}
:::

::::verbatim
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
    fn evaluates_conditionals_without_data_like_the_typescript_engine() {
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
    fn resolves_definitions_like_typescript() {
        let source = "---\nt: 1\n---\n:::define\nname: 'MDRS'\ncount: get('https://api.example/author', '.posts')\n:::\n\n \n${name} ${count}\n:::verbatim\n${name}\n:::";
        assert_eq!(
            resolve_defines_with_fetcher(source, &data).unwrap(),
            "---\nt: 1\n---\nMDRS 2\n:::verbatim\n${name}\n:::"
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
    fn interpolates_inside_math_and_restores_verbatim() {
        let html =
            render_markdown(":::define\nn: 2\n:::\n\n$$x^${n}$$\n\n:::verbatim\n<b>\n:::").unwrap();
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
}
