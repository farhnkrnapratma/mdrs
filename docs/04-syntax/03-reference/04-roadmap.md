# Roadmap

MDRS is its own project: the Rust renderer in this repository is the reference implementation, published as the crate [`mdrs`](https://crates.io/crates/mdrs) and the npm package [`@mdrs/core`](https://www.npmjs.com/package/@mdrs/core).

## The name

- **MDRS** stands for **Markdown Rich Syntax**. It also reads as "md + rs" (Rust), the way MDX reads as "md + jsx".
- File extension: **`.mdrs`** (`FILE_EXTENSION` and `is_mdrs_path` in the crate, `isMdrsPath` in `@mdrs/core`).
- The unscoped npm name `mdrs` can't be used: npm rejects it as "too similar to existing packages md5, ms, mri, cors". Every package lives in the `@mdrs` npm org.

## Packages

| Package | What it is |
| --- | --- |
| crate [`mdrs`](https://crates.io/crates/mdrs) | The renderer, the sanitizer, the expression language and, behind the `language` feature, the analysis the language server uses |
| crate [`mdrs-language-server`](https://crates.io/crates/mdrs-language-server) | The language server binary ([Language server](../../03-language-server.md)) |
| npm [`@mdrs/core`](https://www.npmjs.com/package/@mdrs/core) | The renderer as a native addon (napi-rs) for Node.js and Bun and as WebAssembly for browsers and Workers, plus `@mdrs/core/language` and `@mdrs/core/highlight` |
| npm [`@mdrs/cli`](https://www.npmjs.com/package/@mdrs/cli) | The `mdrs-language-server` command, with a native binary per platform |
| npm [`@mdrs/mcp`](https://www.npmjs.com/package/@mdrs/mcp) | An MCP server that lets agents render and check MDRS |

`get()` is answered by the host: a Rust `Fetcher`, or from JavaScript an async fetcher or a map of responses ([Live data guide](../../02-guides/02-live-data.md)). Math is typeset by [katex-rs](https://crates.io/crates/katex-rs) and Mermaid diagrams are drawn by [pelers](https://github.com/farhnkrnapratma/pelers), both in Rust.

## Compatibility work

Plain Markdown renders as plain Markdown ([Compatibility](01-compatibility.md)). The next step is running the CommonMark spec examples as a test suite, normalising away the extra classes and wrappers.

## Behaviour to make configurable

These parts are fixed today and may become render options:

- The CDN image pattern that triggers AVIF + WebP `<picture>` output ([Media and embeds](../02-extensions/09-media-and-embeds.md)).
- Icon libraries (Lucide, Bootstrap Icons).
- The size and nesting limits.

## Language tooling

| Tool | Plan |
| --- | --- |
| Language server | Shipped: diagnostics, completion, hover, symbols, folding and variable navigation over LSP, with the same analysis available in the browser through `@mdrs/core/language`. Still planned: icon name completion and footnote navigation |
| Syntax highlighting | Shipped for highlight.js (`@mdrs/core/highlight`) and as a TextMate grammar in the VS Code extension. Planned: a `tree-sitter-mdrs` grammar and GitHub Linguist support |
| Formatter | `mdrs fmt`, exposed to Prettier through a plugin |
| Linter | `mdrs lint`: unclosed or unknown directives, missing required attributes, unused variables, broken footnote and heading links |
| Editors | Shipped: a VS Code and VSCodium extension that bundles the grammar and the language server ([Language server](../../03-language-server.md#vs-code-and-vscodium)). |

Source: `Cargo.toml`, `package.json`, `language-server/Cargo.toml`, `cli/package.json`, `mcp/package.json`.

---

[← Styling and theming](03-styling.md) · [Syntax reference](../README.md) · [Documentation index](../../README.md) · [Reference →](../../05-reference/README.md)
