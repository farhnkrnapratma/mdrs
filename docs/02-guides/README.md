# Guides

Task-oriented pages for building with MDRS. Each one assumes you have [installed](../01-getting-started/01-installation.md) the renderer.

| Guide | Covers |
| --- | --- |
| [Rendering pages](01-rendering-pages.md) | `prepareMarkdownPage`, heading ids and a table of contents, internal and external links, styling the output |
| [Live data](02-live-data.md) | `get()` in `:::define`: fetchers, stored responses, validating before save, and a safe server-side fetcher |
| [Browsers and WebAssembly](03-browsers-and-webassembly.md) | The `browser` export, loading on demand, the small sanitizer module, Cloudflare Workers |
| [Storing rendered HTML](04-storing-rendered-html.md) | Rendering once and serving many times, `RENDER_VERSION`, refreshing live data |
| [Frontmatter and imports](05-frontmatter-and-imports.md) | Reading YAML frontmatter, importing posts, plain text for excerpts and search |
| [Using MDRS from Rust](06-rust.md) | Options, errors, a `Fetcher` |
| [AI assistants](07-ai-assistants.md) | The MCP server and the agent skill |

Each guide lists its prerequisites first and ends with troubleshooting and next steps.

---

[← Quick start](../01-getting-started/02-quick-start.md) · [Documentation index](../README.md) · [Rendering pages →](01-rendering-pages.md)
