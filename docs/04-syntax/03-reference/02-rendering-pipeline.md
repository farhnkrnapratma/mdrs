# Rendering pipeline

MDRS renders in two phases: a render pass that turns the source into sanitized HTML, and an optional browser pass that adds interactivity. Knowing the order explains most of the rules on the other pages, for example why code protects directives and why `${…}` works inside math. File names below are relative to `src/` in this repository; `lib.rs` runs the steps in order.

## Render pass

```mermaid
flowchart TD
    A[Source] --> A1["Strip U+E000/U+E001,<br/>remove YAML frontmatter<br/>(placeholders.rs, frontmatter.rs)"]
    A1 --> B["Extract and evaluate the :::define block<br/>(define/block.rs, define/evaluate.rs)"]
    B --> D["Extract :::literal blocks<br/>as escaped pre (literal.rs)"]
    D --> D1[":::if blocks, then ${if} with :::define<br/>(define/conditionals.rs; code skipped)"]
    D1 --> E["Protect ${…}<br/>(define/interpolation.rs; only with :::define;<br/>code and \${ skipped)"]
    E --> F["Extract math<br/>$$ … $$ and :::math (math.rs)"]
    F --> G[Resolve interpolation]
    G --> I["Extract :::references<br/>(references.rs)"]
    I --> K["Parse directives<br/>:::name … ::: and ::tab … ::<br/>(containers.rs, icons.rs)"]
    K --> L["pulldown-cmark: CommonMark, tables, task lists, footnotes,<br/>with MDRS inline, block and footnote mapping<br/>(markdown.rs, inline.rs, blocks.rs, footnotes.rs)"]
    L --> H["Typeset math with KaTeX<br/>(math.rs, interpolation inside formulas resolved first)"]
    H --> M["Style details blocks, build steps<br/>(details.rs, steps.rs)"]
    M --> O["Place References, restore literal blocks<br/>(references.rs, literal.rs)"]
    O --> Q["Allowlist sanitizer (sanitize.rs)"]
    Q --> R["Heading IDs (mdrs- IDs), same-document links,<br/>table of contents (headings.rs)"]
    R --> S["Draw Mermaid diagrams with pelers<br/>(diagrams.rs)"]
```

`render_markdown_unsafe` runs every step except the sanitizer and the heading pass, `render_markdown` adds the sanitizer, and `prepare_markdown_page` adds heading IDs, rewrites same-document links to them, and builds the table of contents.

Internal placeholders are wrapped in the private-use characters U+E000 and U+E001 (`placeholders.rs`). Those characters are removed from the source first, so no input can forge or collide with a placeholder.

Code spans and fenced code blocks are swapped for placeholders before the conditional, define, math and directive passes run, and restored afterwards. That's why MDRS syntax inside code stays literal.

## Browser pass

The HTML is complete without JavaScript. A host that wants copy buttons, tab switching, charts and heading anchors runs a browser pass after the HTML is in the page, for example `@docvelte/dom` from [docvelte](https://github.com/farhnkrnapratma/docvelte):

1. Code blocks: header bar, copy, download, options menu, line numbers, `mark=` highlighting, wrap, clean mode. Highlighting comes from highlight.js, with the `mdrs` grammar from `@mdrs/mdrs/highlight`.
2. Tabs: tab switching, `key` sync, snippet controls, number-key shortcuts.
3. Details: the <kbd>E</kbd> shortcut.
4. Charts: parses chart specs and draws them.
5. Heading anchors: the ¶ links, and mapping `#setup` to `#mdrs-setup` when the page scrolls to a hash.

## Public functions

The Rust crate `mdrs` and the npm package `@mdrs/mdrs` expose the same functions; JavaScript names are camelCase (`renderMarkdown` for `render_markdown`). See the [JavaScript API](../../05-reference/01-javascript-api.md) and the [Rust API](../../05-reference/02-rust-api.md).

| Rust | Purpose |
| --- | --- |
| `render_markdown`, `render_markdown_with_options`, `render_markdown_with_fetcher` | Full render, sanitized |
| `render_markdown_unsafe` | The same without the sanitizer; only for trusted post-processing |
| `prepare_markdown_page`, `prepare_markdown_page_with_fetcher` | Render plus heading IDs, same-document links and headings, returns `{ html, headings }` |
| `inject_heading_ids`, `prefix_hash_links`, `extract_headings` | Heading IDs, same-document links and table of contents |
| `extract_frontmatter`, `import_post_document` | YAML frontmatter, and the frontmatter fields a document importer fills in |
| `sanitize_html`, `sanitize_url` | The allowlist sanitizer and URL check |
| `extract_define_block`, `validate_define_for_save`, `MAX_DOCUMENT_LENGTH` | `:::define` placement, validation (including conditionals) and the size limit |
| `check_get_url`, `get_urls`, `Fetcher`, `NoFetcher` | Building blocks for a `get()` fetcher |
| `resolve_defines`, `resolve_defines_with_fetcher` | Markdown source with the `:::define` block removed, its conditionals resolved and its variables filled in; code, escaped variables and `:::literal` stay literal |
| `markdown_to_plain_text`, `decode_html_entities` | A plain-text version of a document |
| `uses_live_data` | Whether a document calls `get()` inside an active `:::define` or in a `:::if` condition |

Pass a `Fetcher` to enable [`get()`](../02-extensions/14-live-data.md). From JavaScript, pass an async fetcher (`renderMarkdownWithFetcher`) or a map of responses (`renderMarkdownWithResponses`). Without one, `get()` renders an error marker. The renderer checks each URL with `check_get_url`, fetches each URL once per render and allows at most 10 different URLs per document before it calls the fetcher. Response size, timeouts and redirects are the fetcher's business; a fetcher that runs on a server should refuse private addresses and redirects ([Live data guide](../../02-guides/02-live-data.md#a-safe-fetcher-on-a-server)).

## Render version

`RENDER_VERSION` changes whenever the renderer's output for the same source changes. A host that stores rendered HTML can stamp it with the version and render again when the stamp differs. `uses_live_data` tells such a host which stored renders depend on `get()` and need refreshing.

## Limits

| Limit | Value | Behavior |
| --- | --- | --- |
| Document size | 500,000 characters | Rendering fails with `Markdown document is too large` |
| Rendered output | 2,000,000 characters | Rendering fails with `Markdown document is too large` |
| Directive nesting | 16 levels | Deeper opening lines are plain text |
| `get()` URLs | 10 different URLs per document | Further URLs render a `[define error]` marker |
| `:::if` nesting | 16 levels | Deeper `:::if` lines are plain text |
| `${if}` nesting | 8 levels | Deeper `${if}` renders a `[define error]` marker |
| Expression nesting | 64 levels | Deeper expressions render a `[define error]` marker |
| Frontmatter nesting | 16 levels | Deeper YAML is a parse error |

Source: `src/lib.rs`, `src/markdown.rs`, `src/frontmatter.rs`, `src/placeholders.rs`, `src/define/parser.rs`.

---

[← Compatibility](01-compatibility.md) · [Syntax reference](../README.md) · [Documentation index](../../README.md) · [Styling and theming →](03-styling.md)
