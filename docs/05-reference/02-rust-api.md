# Rust API

The crate `mdrs` is documented in full on [docs.rs](https://docs.rs/mdrs). This page maps it to the JavaScript API, which has the same functions with camelCase names.

## Functions

| Rust | JavaScript | Returns |
| --- | --- | --- |
| `render_markdown(md)` | `renderMarkdown(md)` | `Result<String, RenderError>`, sanitized HTML |
| `render_markdown_with_options(md, &options)` | `renderMarkdown(md, options)` | The same, with [options](03-render-options.md) |
| `render_markdown_with_fetcher(md, &fetcher, &options)` | `renderMarkdownWithFetcher`, `renderMarkdownWithResponses` | The same, answering `get()` with a `Fetcher` |
| `render_markdown_unsafe(md, &options)` | `renderMarkdownUnsafe` | HTML without the final sanitizing pass |
| `prepare_markdown_page(md, &options)` | `prepareMarkdownPage` | `Result<PreparedMarkdownPage, RenderError>` |
| `prepare_markdown_page_with_fetcher(md, &fetcher, &options)` | `prepareMarkdownPageWithFetcher` | The same, with a `Fetcher` |
| `resolve_defines(md)`, `resolve_defines_with_fetcher(md, &fetcher)` | `resolveDefines`, `resolveDefinesWithFetcher` | `Result<String, RenderError>`, Markdown with variables filled in |
| `get_urls(md, &fetcher)` | `getUrls` | `Result<Vec<String>, RenderError>` |
| `get_validation_urls(md, &fetcher)` | (used inside `validateDefineForSave`) | The URLs save validation reaches, across every branch |
| `validate_define_for_save(md, &fetcher)` | `validateDefineForSave` | `Vec<DefineIssue>`, empty when the document is fine |
| `extract_define_block(md)` | `extractDefineBlock` | `DefineBlock` |
| `uses_live_data(md)` | `usesLiveData` | `bool` |
| `check_get_url(url)` | `checkGetUrl` | `Result<String, String>` |
| `sanitize_html(html)` | `sanitizeHtml` | `String` |
| `sanitize_url(href)` | `sanitizeUrl` | `Option<&str>` |
| `inject_heading_ids(html)`, `prefix_hash_links(html)`, `extract_headings(html)` | the same names in camelCase | `String`, `String`, `Vec<HeadingItem>` |
| `extract_frontmatter(md)` | `extractFrontmatter` | `Frontmatter<'_>`, borrowing the body from the input |
| `import_post_document(text)` | `importPostDocument` | `ImportedPost` |
| `markdown_to_plain_text(md)`, `decode_html_entities(text)` | the same names in camelCase | `String` |
| `is_mdrs_path(&Path)` | `isMdrsPath(string)` | `bool` |

## Constants

| Constant | Value |
| --- | --- |
| `RENDER_VERSION: u32` | Changes whenever the same source renders to different HTML |
| `MAX_DOCUMENT_LENGTH: usize` | `500_000` UTF-16 code units of input |
| `MAX_RENDERED_OUTPUT_LENGTH: usize` | `2_000_000` UTF-16 code units of expanded definitions or HTML |
| `FILE_EXTENSION: &str` | `"mdrs"` |

## Types

| Type | Fields or variants |
| --- | --- |
| `RenderOptions` | `internal_origins: Vec<String>`, `diagrams: Diagrams`; `Default` |
| `Diagrams` | `Pelers` (default), `Placeholder` |
| `PreparedMarkdownPage` | `html: String`, `headings: Vec<HeadingItem>` |
| `HeadingItem` | `id: String`, `text: String`, `level: u8` |
| `RenderError` | `DocumentTooLarge { actual, maximum }`, `InvalidDocument(String)` |
| `Fetcher` | Trait with `fn get(&self, url: &str) -> Result<serde_json::Value, String>`; implemented for matching closures |
| `NoFetcher` | A `Fetcher` that fails every call |
| `DefineIssue` | `message: String`, `key: Option<String>` |
| `DefineBlock` | The `:::define` entries, the body and placement errors |
| `Frontmatter<'a>` | The parsed mapping, the body and an optional error |
| `ImportedPost` | `title`, `excerpt`, `tags`, `body`, `ignored`, `error` |

## Features

| Feature | Adds |
| --- | --- |
| (default, none) | Everything above |
| `language` | The `mdrs::language` module: `analyze`, `complete`, `hover`, `document_symbols`, `folding_ranges`, `definition`, `references`, `document_highlights`, `directives`, `directive_spec`, `url_problem`, `path_problem` |
| `napi`, `wasm`, `wasm-sanitize`, `wasm-language` | Bindings for the npm package's native addon and WebAssembly modules |

The `language` API returns LSP-shaped values; [Language server](../03-language-server.md#library) describes it.

## Minimum Rust version

The crate uses the 2024 edition, so it needs Rust 1.85 or newer. It declares no `rust-version`, so a dependency may need a newer compiler.

## See also

- [JavaScript API](01-javascript-api.md)
- [Using MDRS from Rust](../02-guides/06-rust.md)

---

[← JavaScript API](01-javascript-api.md) · [Documentation index](../README.md) · [Render options →](03-render-options.md)
