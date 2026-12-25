<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/mdrs-wordmark-lockup-dark.svg">
    <img src="assets/logo/mdrs-wordmark-lockup.svg" alt="MDRS" width="360">
  </picture>
</p>

# MDRS

MDRS (Markdown Rich Syntax) is Markdown with callouts, tabs, steps, math, diagrams and document variables, and this is its reference renderer: Rust, for Node.js, Bun, browsers and Rust programs.

[![CircleCI](https://dl.circleci.com/status-badge/img/circleci/stZqvYiNAK17m5zy7ERCb/EGBRyRQ9CWeyLiSDGguM5Z/tree/main.svg?style=svg)](https://dl.circleci.com/status-badge/redirect/circleci/stZqvYiNAK17m5zy7ERCb/EGBRyRQ9CWeyLiSDGguM5Z/tree/main) [![npm](https://img.shields.io/npm/v/@mdrs/core?label=npm)](https://www.npmjs.com/package/@mdrs/core) [![crates.io](https://img.shields.io/crates/v/mdrs?label=crates.io)](https://crates.io/crates/mdrs) ![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)

## Example

```ts
import { renderMarkdown } from "@mdrs/core";

console.log(renderMarkdown(`:::define
project: "MDRS"
:::

# Hello from \${project}

:::tip
Directives open with \`:::name\` and close with a bare \`:::\`.
:::`));
```

Output:

```html
<h1>Hello from MDRS</h1>
<div class="mdrs-alert mdrs-alert--tip">
  <div class="mdrs-alert-title">
    <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="mdrs-icon mdrs-icon-lightbulb"><path d="M15 14c.2-1 .7-1.7 1.5-2.5 1-.9 1.5-2.2 1.5-3.5A6 6 0 0 0 6 8c0 1 .2 2.2 1.5 3.5.7.7 1.3 1.5 1.5 2.5"/><path d="M9 18h6"/><path d="M10 22h4"/></svg>
    <span>Tip</span>
  </div>
  <div class="mdrs-alert-content">
<p>Directives open with <code>:::name</code> and close with a bare <code>:::</code>.</p>
</div>
</div>
```

## Quick start

```sh
mkdir hello-mdrs && cd hello-mdrs
bun add @mdrs/core
echo 'import { renderMarkdown } from "@mdrs/core"; console.log(renderMarkdown("# Hello\n\nA **rich** document."));' > render.ts
bun render.ts
```

```html
<h1>Hello</h1>
<p>A <strong>rich</strong> document.</p>
```

## Features

- **A superset of Markdown:** a plain Markdown document renders as it would anywhere else; MDRS syntax only takes effect where Markdown has no meaning.
- **Rich blocks:** callouts, collapsible details, tabs, steps, seven task states, media embeds, references.
- **Math and diagrams on the server:** KaTeX math and Mermaid diagrams render to HTML and SVG, with no script on the page.
- **Document variables and live data:** `:::define`, expressions, conditionals and `get()` from JSON APIs through a fetcher you control.
- **Safe output:** an allowlist sanitizer, safe URLs, and `mdrs-` prefixed classes and ids, so untrusted documents cannot take over the page.
- **One renderer everywhere:** a Rust crate, a native addon for Node.js and Bun, and WebAssembly for browsers and edge runtimes, all with the same output.
- **Editor and assistant support:** `mdrs-language-server` for any LSP editor, an agent skill and an MCP server.

## Documentation

Read the documentation at [mdrs.fkp.my.id](https://mdrs.fkp.my.id), or in [`docs/`](https://github.com/farhnkrnapratma/mdrs/blob/main/docs/README.md). Start with [Installation](https://github.com/farhnkrnapratma/mdrs/blob/main/docs/01-getting-started/01-installation.md) and the [Quick start](https://github.com/farhnkrnapratma/mdrs/blob/main/docs/01-getting-started/02-quick-start.md). The [syntax reference](https://github.com/farhnkrnapratma/mdrs/blob/main/docs/04-syntax/README.md) is the specification of the language. The site's source is in [`website/`](website).

## Contributing, security and license

- [`CONTRIBUTING.md`](https://github.com/farhnkrnapratma/mdrs/blob/main/CONTRIBUTING.md) explains how to build, test and submit changes.
- Everyone taking part in this project follows the [Code of Conduct](https://github.com/farhnkrnapratma/mdrs/blob/main/CODE_OF_CONDUCT.md).
- [`SECURITY.md`](https://github.com/farhnkrnapratma/mdrs/blob/main/SECURITY.md) explains how to report a vulnerability.
- Licensed under either of the [Apache License, Version 2.0](https://github.com/farhnkrnapratma/mdrs/blob/main/LICENSE-APACHE) or the [MIT License](https://github.com/farhnkrnapratma/mdrs/blob/main/LICENSE-MIT), at your option. Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this project by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
