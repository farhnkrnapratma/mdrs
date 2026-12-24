# Documentation

MDRS (Markdown Rich Syntax) is Markdown with directives, math, diagrams, charts, references and document variables on top. This repository holds its reference renderer: the Rust crate `mdrs`, the npm package `@mdrs/core` (a native addon for Node.js and Bun, and WebAssembly for browsers), and the language server.

New to MDRS? Start with [Installation](01-getting-started/01-installation.md), then the [Quick start](01-getting-started/02-quick-start.md).

## The syntax reference is the specification

[`04-syntax/`](04-syntax/README.md) is the normative specification of the MDRS language. What it says a document means is what MDRS means, and the Rust renderer in this repository is held to it: every `mdrs` example on those pages, and the whole [showcase](04-syntax/SHOWCASE.md), is rendered by the test suite and compared with the stored output in `tests/fixtures/render.json`. A change to the language starts as a change to those pages.

The other sections describe the renderer: how to install it, use it and look up its API.

## Sections

| Section | Read it to |
| --- | --- |
| [1. Getting started](01-getting-started/README.md) | Install the renderer and render a first document in Node.js, Bun, a browser or Rust |
| [2. Guides](02-guides/README.md) | Finish a task: pages with a table of contents, live data, browsers, stored HTML, imports, Rust, AI assistants |
| [3. Language server](03-language-server.md) | Get diagnostics, completion and hover for `.mdrs` files in your editor |
| [4. Syntax reference](04-syntax/README.md) | Look up what a construct means and the HTML it renders to (the specification) |
| [5. Reference](05-reference/README.md) | Look up a function, an option, the output format, a limit or a fix for a problem |
| [6. Explanation](06-explanation/README.md) | Understand the security model and how MDRS stays compatible with Markdown |

## Every page

### 1. Getting started

| Page | You learn |
| --- | --- |
| [Installation](01-getting-started/01-installation.md) | Which packages to install, the supported platforms, and how to check the install |
| [Quick start](01-getting-started/02-quick-start.md) | How to render a first document in Node.js or Bun, a browser and Rust |

### 2. Guides

| Page | You can |
| --- | --- |
| [Rendering pages](02-guides/01-rendering-pages.md) | Render a page with heading ids, a table of contents and correct links, and style it |
| [Live data](02-guides/02-live-data.md) | Answer `get()` with a fetcher or stored responses, safely |
| [Browsers and WebAssembly](02-guides/03-browsers-and-webassembly.md) | Load the renderer in a browser or an edge runtime |
| [Storing rendered HTML](02-guides/04-storing-rendered-html.md) | Render once, serve many times, and know when to render again |
| [Frontmatter and imports](02-guides/05-frontmatter-and-imports.md) | Read frontmatter, import posts and get plain text for excerpts |
| [Using MDRS from Rust](02-guides/06-rust.md) | Render, handle errors and answer `get()` from Rust |
| [AI assistants](02-guides/07-ai-assistants.md) | Teach an assistant MDRS with the agent skill or the MCP server |

### 3. Language server

| Page | You can |
| --- | --- |
| [Language server](03-language-server.md) | Install `mdrs-language-server`, set up your editor, and use the analysis and the highlight.js grammar as libraries |

### 4. Syntax reference

Standard Markdown:

| Page | Covers |
| --- | --- |
| [Paragraphs and headings](04-syntax/01-markdown/01-paragraphs-and-headings.md) | Paragraphs, line breaks, headings and heading ids |
| [Emphasis and inline text](04-syntax/01-markdown/02-emphasis-and-inline.md) | Bold, italic, strikethrough, escapes and entities |
| [Links and images](04-syntax/01-markdown/03-links-and-images.md) | Links, URL safety and images |
| [Lists](04-syntax/01-markdown/04-lists.md) | Bulleted, numbered, nested and task lists |
| [Blockquotes and tables](04-syntax/01-markdown/05-blockquotes-and-tables.md) | Quotes, tables and alignment |
| [Code](04-syntax/01-markdown/06-code.md) | Code spans and code blocks |
| [Footnotes](04-syntax/01-markdown/07-footnotes.md) | Footnotes and back-links |
| [Raw HTML](04-syntax/01-markdown/08-raw-html.md) | Which HTML survives the sanitizer |

MDRS extensions:

| Page | Covers |
| --- | --- |
| [Frontmatter](04-syntax/02-extensions/01-frontmatter.md) | YAML metadata at the top of a document |
| [Directives](04-syntax/02-extensions/02-directives.md) | The `:::` grammar every block extension shares |
| [Callouts](04-syntax/02-extensions/03-callouts.md) | `:::note`, `:::tip` and the other callouts |
| [Details](04-syntax/02-extensions/04-details.md) | Collapsible sections |
| [Tabs and snippets](04-syntax/02-extensions/05-tabs-and-snippets.md) | `:::tabs`, `:::snippets` and `::tab` |
| [Steps](04-syntax/02-extensions/06-steps.md) | Numbered timelines |
| [Code blocks](04-syntax/02-extensions/07-code-blocks.md) | File names, marked lines, diffs and commands |
| [Task states](04-syntax/02-extensions/08-task-states.md) | Seven checkbox states |
| [Media and embeds](04-syntax/02-extensions/09-media-and-embeds.md) | Video, images and embeds |
| [Math](04-syntax/02-extensions/10-math.md) | Inline and block math |
| [Diagrams and charts](04-syntax/02-extensions/11-diagrams-and-charts.md) | Mermaid and chart fences |
| [References](04-syntax/02-extensions/12-references.md) | A bibliography for footnotes |
| [Variables](04-syntax/02-extensions/13-variables.md) | `:::define`, expressions and `${…}` |
| [Live data](04-syntax/02-extensions/14-live-data.md) | `get(url, path)` in expressions |
| [Escaping](04-syntax/02-extensions/15-escaping.md) | Writing MDRS syntax literally |
| [Conditionals](04-syntax/02-extensions/16-conditionals.md) | `:::if` and inline `${if}` |

Language reference:

| Page | Covers |
| --- | --- |
| [Compatibility](04-syntax/03-reference/01-compatibility.md) | Every case where plain Markdown could be misread, and what MDRS renders |
| [Rendering pipeline](04-syntax/03-reference/02-rendering-pipeline.md) | The order of the rendering stages |
| [Styling](04-syntax/03-reference/03-styling.md) | The `mdrs-*` class and id contract |
| [Roadmap](04-syntax/03-reference/04-roadmap.md) | What is planned |
| [Showcase](04-syntax/SHOWCASE.md) | One document that uses every feature |

### 5. Reference

| Page | Lists |
| --- | --- |
| [JavaScript API](05-reference/01-javascript-api.md) | Every export of `@mdrs/core` and its entry points |
| [Rust API](05-reference/02-rust-api.md) | The crate's functions, types and features |
| [Render options](05-reference/03-render-options.md) | `internalOrigins` and `diagrams` |
| [Output](05-reference/04-output.md) | What the rendered HTML contains |
| [Command line](05-reference/05-command-line.md) | `mdrs-language-server` and `mdrs-mcp` |
| [Limits](05-reference/06-limits.md) | Size, nesting and request limits |
| [Troubleshooting](05-reference/07-troubleshooting.md) | Common problems and their fixes |

### 6. Explanation

| Page | Explains |
| --- | --- |
| [Security](06-explanation/01-security.md) | What the renderer guarantees and what stays your job |
| [Compatibility](06-explanation/02-compatibility.md) | Markdown compatibility, runtimes and the pre-release policy |

## Words used in these docs

| Word | Meaning |
| --- | --- |
| Directive | A block that opens with `:::name` and closes with a bare `:::`, such as `:::note` |
| Define block | The `:::define` block that declares a document's variables |
| Fetcher | Your function that answers the `get()` calls in a define block |
| Sanitizer | The allowlist step that removes unsafe HTML from the output |
| Native addon | The compiled renderer that Node.js and Bun load |
