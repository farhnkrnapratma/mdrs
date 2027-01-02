# Changelog

All notable changes to MDRS are recorded here: the `mdrs` crate, `@mdrs/mdrs`, `@mdrs/lsp`, `@mdrs/mcp`, the `mdrs-language-server` binary and the editor extensions, which share one version (the extensions map it to `major.minor.patch`, see [`extensions/README.md`](extensions/README.md)). The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html); a pre-release carries the day it was tagged (`X.Y.Z-alpha.YYYYMMDD.N`, `-beta.…`, `-rc.…`).

## [Unreleased]

### Fixed

- `:::tabs` and `:::snippets` put `role="tablist"` on the tab bar (`mdrs-tabs-nav`, `mdrs-snippets-nav`) instead of the header, so the copy and options buttons of a snippets group are no longer inside the tab list, which accessibility checkers reported. `RENDER_VERSION` is now 11; re-render stored HTML.

## [0.1.0-alpha.20270102.2] - 2027-01-02

### Changed

- Library, binary and extension code no longer calls `unwrap`, `expect` or `panic!` outside tests, and Clippy now rejects them. The sanitizer slices untrusted HTML without indexing. Rendered output is unchanged.
- The `mdrs` crate depends on `pelers` 0.1.0-alpha.20270102.2, which returns errors instead of panicking on inconsistent diagram state. Diagram output is unchanged, apart from the version that an `info` diagram prints.

## [0.1.0-alpha.20270102.1] - 2027-01-02

The first release of MDRS (Markdown Rich Syntax): a superset of Markdown with rich blocks, math, diagrams and live data, rendered to safe HTML by one Rust renderer.

### Added

- The MDRS syntax on top of CommonMark and GitHub Flavored Markdown: callouts, collapsible details, tabs, steps, seven task states, media embeds, references, `:::literal` blocks, document variables with `:::define`, expressions and conditionals, and `get()` from JSON APIs through a fetcher you control. A plain Markdown document renders as it would anywhere else.
- KaTeX math and Mermaid diagrams (drawn by pelers) rendered to HTML and SVG on the server, with no script on the page.
- Safe output: an allowlist sanitizer, URL checks, and `mdrs-` prefixed classes and ids. Heading ids follow GitHub's rules, so links written for GitHub resolve. `RENDER_VERSION` tells stored renders apart.
- The Rust crate `mdrs`, and the npm package `@mdrs/mdrs`: a prebuilt native addon for Node.js and Bun on Linux (x64 and arm64, glibc), macOS (x64 and arm64) and Windows (x64 and arm64), and WebAssembly builds for browsers, edge runtimes and other platforms through `@mdrs/mdrs/lazy`, all with the same output.
- Editor support: `mdrs-language-server` (diagnostics, completion, hover, outline, folding, go to definition and references) from `@mdrs/lsp` or Cargo, a VS Code extension and a Zed extension.
- Assistant support: an agent skill and the MCP server `@mdrs/mcp`.
- Documentation: getting started, guides, the language server, the syntax reference (which is the specification), the API and option reference, limits, troubleshooting, and notes on security and compatibility.

[Unreleased]: https://github.com/farhnkrnapratma/mdrs/compare/v0.1.0-alpha.20270102.2...develop
[0.1.0-alpha.20270102.2]: https://github.com/farhnkrnapratma/mdrs/compare/v0.1.0-alpha.20270102.1...v0.1.0-alpha.20270102.2
[0.1.0-alpha.20270102.1]: https://github.com/farhnkrnapratma/mdrs/releases/tag/v0.1.0-alpha.20270102.1
