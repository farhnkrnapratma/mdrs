# Compatibility

This page explains how MDRS relates to other Markdown, where the renderer runs, and what the pre-release version means for you.

## With other Markdown

MDRS is a drop-in superset of Markdown. A document written for a CommonMark renderer means the same thing in MDRS: block and inline parsing is done by [pulldown-cmark](https://crates.io/crates/pulldown-cmark) with GitHub's tables, task lists, strikethrough and footnotes. MDRS syntax only takes effect where plain Markdown has no meaning, such as a closed `:::note` block, or where a document opts in, as `${…}` does with a `:::define` block.

The output is richer than a reference renderer's (`mdrs-*` classes, wrappers, heading ids, external-link icons) and raw HTML is sanitized, as on GitHub. [Compatibility](../04-syntax/03-reference/01-compatibility.md) in the syntax reference lists every case where plain Markdown could be misread and what MDRS renders for it.

Going the other way, an MDRS document shown by a plain Markdown renderer stays readable: directives appear as `:::` lines around ordinary Markdown.

## Runtimes

| Runtime | How `@mdrs/mdrs` runs |
| --- | --- |
| Node.js | Native addon, on the platforms listed in [Installation](../01-getting-started/01-installation.md#supported-platforms) |
| Bun | The same native addon |
| Browsers | WebAssembly, through the `browser` export condition or `@mdrs/mdrs/lazy` |
| Cloudflare Workers and other hosts that run WebAssembly | `@mdrs/mdrs/lazy` with `load(module)` |

The native addon and the WebAssembly module are built from the same Rust code and return the same output; the test suite renders a set of documents with both and checks that they agree.

## Versions

MDRS follows [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html) and is still before 1.0, in pre-releases such as `0.1.0-alpha.20270102.2`. So:

- a new release can change syntax or output, and breaking changes are listed in the [changelog](https://github.com/farhnkrnapratma/mdrs/blob/main/CHANGELOG.md);
- `RENDER_VERSION` tells stored renders apart ([Storing rendered HTML](../02-guides/04-storing-rendered-html.md));
- pin exact versions, and note that `cargo install` needs an explicit `--version` for a pre-release.

The crate (which also builds the language server), `@mdrs/mdrs`, `@mdrs/lsp` and `@mdrs/mcp` are released together with the same version number.

## See also

- [Compatibility in the syntax reference](../04-syntax/03-reference/01-compatibility.md)
- [Installation](../01-getting-started/01-installation.md)

---

[← Security](01-security.md) · [Documentation index](../README.md)
