# MDRS for Visual Studio Code

Language support for [MDRS](https://github.com/farhnkrnapratma/mdrs) (Markdown Rich Syntax), a superset of Markdown with callouts, tabs, math, diagrams and variables. Files ending in `.mdrs` open as MDRS.

## Features

From [`mdrs-language-server`](https://github.com/farhnkrnapratma/mdrs/blob/main/docs/03-language-server.md):

- Diagnostics while you type (unknown directives, unclosed blocks, bad attributes, variable errors)
- Completion for directive names, attributes and variables
- Hover documentation for directives and variables
- Outline, folding, go to definition, find references and highlights

The extension also highlights frontmatter, `:::directive` lines with their attributes and `${…}` expressions on top of the regular Markdown grammar.

## The language server

The extension starts the first of these it finds:

1. The binary in the `mdrs.server.path` setting.
2. The binary bundled in the extension. Platform builds for Linux, macOS and Windows on x64 and arm64 include it, so they work offline.
3. `mdrs-language-server` on your `PATH`.
4. A copy downloaded from the matching [GitHub release](https://github.com/farhnkrnapratma/mdrs/releases), checked against its `SHA256SUMS` before it is used.

On other platforms, install the server with `cargo install mdrs-language-server --version <version>` and set `mdrs.server.path`.

## Settings

| Setting | Default | Meaning |
| --- | --- | --- |
| `mdrs.server.path` | empty | Path to an `mdrs-language-server` binary |
| `mdrs.trace.server` | `off` | Log the LSP messages in the output panel |

Run **MDRS: Restart Language Server** from the command palette after changing the server.

## Versions

The extension starts the language server of the same MDRS release. Its version is mapped from the MDRS version because the Marketplace only accepts `major.minor.patch`: `0.1.0-alpha.10` is published as the pre-release `0.1.10`. See [`extensions/README.md`](https://github.com/farhnkrnapratma/mdrs/blob/main/extensions/README.md).

## License

MIT OR Apache-2.0.
