# Documentation

MDRS (Markdown Rich Syntax) is Markdown with directives, math, diagrams, charts, references and document variables on top. This repository holds its reference renderer: the Rust crate `mdrs`, the npm package `@mdrs/core` (a native addon for Node.js and Bun, and WebAssembly for browsers), and the language server.

| Section | Read it to |
| --- | --- |
| [Getting started](01-getting-started/README.md) | Install the renderer and render a first document in Node.js, Bun, a browser or Rust |
| [Guides](02-guides/README.md) | Build pages with a table of contents, read live data safely, load the renderer in a browser, store rendered HTML, import documents, and use MDRS from Rust or an AI assistant |
| [Language server](03-language-server.md) | Get diagnostics, completion and hover for `.mdrs` files in your editor |
| [Syntax reference](04-syntax/README.md) | Look up every construct of the MDRS language, with rendered examples |
| [Reference](05-reference/README.md) | Look up every JavaScript and Rust function, the render options, the HTML output and the command-line programs |
| [Topics](06-topics/README.md) | Understand the security model, the limits, compatibility with other Markdown renderers, and fixes for common problems |
