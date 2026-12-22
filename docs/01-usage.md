# Usage

## Platforms

The npm package ships prebuilt native addons as optional dependencies, so nothing is compiled on install:

| OS      | Architectures                                                   |
| ------- | --------------------------------------------------------------- |
| Linux   | x64 and arm64 (glibc and musl), armv7, ppc64le, s390x, riscv64 |
| macOS   | arm64, x64                                                      |
| Windows | x64, arm64, ia32                                                |

## Node.js and Bun

```ts
import { prepareMarkdownPage, renderMarkdown, renderMarkdownWithData } from "@mdrs/core";

const html = renderMarkdown("# Hello\n\nA **rich** document.");

const page = prepareMarkdownPage(source, { internalOrigins: ["https://example.com"] });
page.html;     // the rendered HTML
page.headings; // [{ id, text, level }] for a table of contents

renderMarkdownWithData("Hello ${name}!", JSON.stringify({ name: "Ada" }));
```

| Function                                                                          | Returns                                                                                                    |
| --------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| `renderMarkdown(source, options?)`                                                | HTML                                                                                                       |
| `prepareMarkdownPage(source, options?)`                                           | `{ html, headings }`                                                                                       |
| `resolveDefines(source)`                                                          | The source with `:::define` variables substituted                                                          |
| `renderMarkdownWithData`, `prepareMarkdownPageWithData`, `resolveDefinesWithData` | The same, with a JSON string of values that expressions can read                                           |
| `isMdrsPath(path)`, `FILE_EXTENSION`                                              | Whether a path ends in `.mdrs`, and the extension itself                                                   |

`internalOrigins` lists origins whose links open in the same tab; other links get `target="_blank"`. `diagrams` is `"pelers"` (the default) to draw Mermaid diagrams to inline SVG, or `"placeholder"` to leave them for a browser-side renderer. Invalid definitions and expressions, such as a variable a `:::define` block does not declare, throw an error that names the problem.

## Browsers

Bundlers pick the WebAssembly build through the package's `browser` export, which loads the module before your code runs. To load it on demand, import from `@mdrs/core/lazy` and call `load()` first:

```ts
import { load, renderMarkdown } from "@mdrs/core/lazy";

await load(); // or load(source): a URL, a Response, the bytes or a compiled WebAssembly.Module
renderMarkdown("# Hello");
```

The module file itself is exported as `@mdrs/core/wasm`, for runtimes such as Cloudflare Workers that need to import it as a module.

## Rust

```rust
use mdrs::{RenderOptions, prepare_markdown_page, render_markdown};

let html = render_markdown("# Hello\n\nA **rich** document.")?;
let page = prepare_markdown_page("# Hello", &RenderOptions::default())?;
```

The Rust API mirrors the JavaScript one with snake_case names. Documents are limited to 500,000 bytes of input and 2,000,000 bytes of output.
