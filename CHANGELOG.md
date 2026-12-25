# Changelog

All notable changes to MDRS are recorded here: the `mdrs` crate, `@mdrs/core`, `@mdrs/cli`, `@mdrs/mcp`, the `mdrs-language-server` binary and the editor extensions, which share one version (the extensions map it to `major.minor.patch`, see [`extensions/README.md`](extensions/README.md)). The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow ZeroVer: the major is always 0, so every version is `0.y.z` or a pre-release of one (`0.y.z-alpha.N`, `-beta.N`, `-rc.N`).

## [Unreleased]

## [0.1.0-alpha.1] - 2027-01-02

The first release of MDRS (Markdown Rich Syntax): a superset of Markdown with rich blocks, math, diagrams and live data, rendered to safe HTML by one Rust renderer.

### Added

- The MDRS syntax on top of CommonMark and GitHub Flavored Markdown: callouts, collapsible details, tabs, steps, seven task states, media embeds, references, `:::literal` blocks, document variables with `:::define`, expressions and conditionals, and `get()` from JSON APIs through a fetcher you control. A plain Markdown document renders as it would anywhere else.
- KaTeX math and Mermaid diagrams (drawn by pelers) rendered to HTML and SVG on the server, with no script on the page.
- Safe output: an allowlist sanitizer, URL checks, and `mdrs-` prefixed classes and ids. Heading ids follow GitHub's rules, so links written for GitHub resolve. `RENDER_VERSION` tells stored renders apart.
- The Rust crate `mdrs`, and the npm package `@mdrs/core`: a prebuilt native addon for Node.js and Bun on Linux (x64 and arm64, glibc), macOS (x64 and arm64) and Windows (x64 and arm64), and WebAssembly builds for browsers, edge runtimes and other platforms through `@mdrs/core/lazy`, all with the same output.
- Editor support: `mdrs-language-server` (diagnostics, completion, hover, outline, folding, go to definition and references) from `@mdrs/cli` or Cargo, a VS Code extension and a Zed extension.
- Assistant support: an agent skill and the MCP server `@mdrs/mcp`.
- Documentation: getting started, guides, the language server, the syntax reference (which is the specification), the API and option reference, limits, troubleshooting, and notes on security and compatibility.

[Unreleased]: https://github.com/farhnkrnapratma/mdrs/compare/v0.1.0-alpha.1...develop
[0.1.0-alpha.1]: https://github.com/farhnkrnapratma/mdrs/releases/tag/v0.1.0-alpha.1
