<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/mdrs-wordmark-lockup-dark.svg">
    <img src="assets/logo/mdrs-wordmark-lockup.svg" alt="MDRS" width="360">
  </picture>
</p>

# MDRS

[![CircleCI](https://dl.circleci.com/status-badge/img/circleci/stZqvYiNAK17m5zy7ERCb/EGBRyRQ9CWeyLiSDGguM5Z/tree/main.svg?style=svg)](https://dl.circleci.com/status-badge/redirect/circleci/stZqvYiNAK17m5zy7ERCb/EGBRyRQ9CWeyLiSDGguM5Z/tree/main) [![codecov](https://codecov.io/gh/farhnkrnapratma/mdrs/graph/badge.svg)](https://codecov.io/gh/farhnkrnapratma/mdrs) [![npm](https://img.shields.io/npm/v/@mdrs/core?label=npm)](https://www.npmjs.com/package/@mdrs/core) [![crates.io](https://img.shields.io/crates/v/mdrs?label=crates.io)](https://crates.io/crates/mdrs) [![docs.rs](https://img.shields.io/docsrs/mdrs)](https://docs.rs/mdrs) [![Conventional Commits](https://img.shields.io/badge/Conventional_Commits-1.0.0-fe5196?logo=conventionalcommits&logoColor=white)](https://www.conventionalcommits.org) [![Built with Nix](https://img.shields.io/badge/built_with-Nix-5277C3?logo=nixos&logoColor=white)](https://nixos.org) ![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)

**MDRS (Markdown Rich Syntax)** is a superset of Markdown. A plain Markdown document renders as it would anywhere else, and MDRS adds callouts, collapsible sections, steps, tabs, math, diagrams, extended task lists and document variables on top. This repository is the MDRS renderer: it turns MDRS into sanitized HTML, is written in Rust and is available as a crate, as an npm package for Node.js and Bun, and as WebAssembly for browsers.

MDRS files use the `.mdrs` extension.

> **Alpha.** The API may still change before 1.0.0.

## A taste

```mdrs
:::define
project: "MDRS"
:::

# Hello from ${project}

Plain **Markdown** works as usual.

:::tip
Directives open with `:::name` and close with a bare `:::`.
:::

:::details summary="What is rendered on the server?"
Everything except charts, including math and Mermaid diagrams: $$ e^{i\pi} + 1 = 0 $$
:::
```

The [MDRS syntax guide](https://github.com/farhnkrnapratma/mdrs/blob/main/docs/04-syntax/README.md) describes every construct. This renderer is the reference implementation: every example in the guide is rendered and checked by the test suite.

## Install

```sh
npm install @mdrs/core         # or: bun add @mdrs/core
cargo add mdrs                 # Rust
npm install --global @mdrs/cli # the mdrs-language-server command for editors
```

The npm package ships prebuilt native addons for Linux, macOS and Windows, and WebAssembly for browsers.

## Usage

```ts
import { renderMarkdown } from "@mdrs/core";

const html = renderMarkdown("# Hello\n\nA **rich** document.");
```

## Documentation

The documentation and a browser playground are online at [mdrs.fkp.my.id](https://mdrs.fkp.my.id); the site's source is in [`website/`](website).

- [Getting started](https://github.com/farhnkrnapratma/mdrs/blob/main/docs/01-getting-started/README.md): installation and a first render
- [Guides](https://github.com/farhnkrnapratma/mdrs/blob/main/docs/02-guides/README.md): pages, live data, browsers and WebAssembly, storing HTML, Rust, AI assistants
- [Reference](https://github.com/farhnkrnapratma/mdrs/blob/main/docs/05-reference/README.md): the JavaScript and Rust APIs, options, output and command line
- [Topics](https://github.com/farhnkrnapratma/mdrs/blob/main/docs/06-topics/README.md): security, limits, compatibility and troubleshooting
- [Language server](https://github.com/farhnkrnapratma/mdrs/blob/main/docs/03-language-server.md): editor support, and the analysis and highlight.js grammar as libraries
- [MDRS syntax guide](https://github.com/farhnkrnapratma/mdrs/blob/main/docs/04-syntax/README.md): every construct, with examples and the HTML they render to

## AI assistants

- **Skill:** `bunx skills@latest add farhnkrnapratma/mdrs` installs the `mdrs` agent skill ([`skills/mdrs`](skills/mdrs/SKILL.md)), which teaches the syntax and what this renderer supports.
- **MCP server:** `bunx @mdrs/mcp` runs a stdio [MCP](https://modelcontextprotocol.io) server with `check`, `render`, `syntax` and `directive` tools ([`mcp`](mcp/README.md)). In Claude Code: `claude mcp add mdrs -- bunx @mdrs/mcp`, or the hosted copy with `claude mcp add --transport http mdrs https://mcp.fkp.my.id/mdrs`.

## Contributing

Bug reports and pull requests are welcome. [`CONTRIBUTING.md`](https://github.com/farhnkrnapratma/mdrs/blob/main/CONTRIBUTING.md) explains how to build, test and submit changes.

## License

Licensed under either of the [Apache License, Version 2.0](https://github.com/farhnkrnapratma/mdrs/blob/main/LICENSE-APACHE) or the [MIT License](https://github.com/farhnkrnapratma/mdrs/blob/main/LICENSE-MIT), at your option. Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this project by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
