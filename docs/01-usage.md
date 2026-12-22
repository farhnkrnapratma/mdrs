# Usage

## Platforms

The npm package ships prebuilt native addons as optional dependencies, so nothing is compiled on install:

| OS      | Architectures                                                  |
| ------- | -------------------------------------------------------------- |
| Linux   | x64 and arm64 (glibc and musl), armv7, ppc64le, s390x, riscv64 |
| macOS   | arm64, x64                                                     |
| Windows | x64, arm64, ia32                                               |

## Node.js and Bun

```ts
import {
  prepareMarkdownPage,
  renderMarkdown,
  renderMarkdownWithFetcher,
} from "@mdrs/core";

const html = renderMarkdown("# Hello\n\nA **rich** document.");

const page = prepareMarkdownPage(source, {
  internalOrigins: ["https://example.com"],
});
page.html; // the rendered HTML
page.headings; // [{ id, text, level }] for a table of contents

await renderMarkdownWithFetcher(
  ":::define\nname: get('https://example.com/author.json', '.name')\n:::\n\nHello ${name}!",
  async (url) => (await fetch(url)).json(),
);
```

| Function                                                                                         | Returns                                                                                                       |
| ------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------- |
| `renderMarkdown(source, options?)`                                                               | HTML                                                                                                          |
| `prepareMarkdownPage(source, options?)`                                                          | `{ html, headings }`                                                                                          |
| `resolveDefines(source)`                                                                         | The source with `:::define` variables, conditionals and `${…}` expressions resolved                           |
| `renderMarkdownWithFetcher`, `prepareMarkdownPageWithFetcher`, `resolveDefinesWithFetcher`       | A promise of the same, reading each `get()` URL through an async `(url) => json` fetcher                      |
| `renderMarkdownWithResponses`, `prepareMarkdownPageWithResponses`, `resolveDefinesWithResponses` | The same, synchronously, from a JSON object mapping each `get()` URL to `{ "data": … }` or `{ "error": "…" }` |
| `getUrls(source, responsesJson)`                                                                 | The `get()` URLs the document reaches with those responses                                                    |
| `isMdrsPath(path)`, `FILE_EXTENSION`                                                             | Whether a path ends in `.mdrs`, and the extension itself                                                      |

`internalOrigins` lists origins whose links open in the same tab; other links get `target="_blank"`. `diagrams` is `"pelers"` (the default) to draw Mermaid diagrams to inline SVG, or `"placeholder"` to leave them for a browser-side renderer. An invalid expression, such as a variable a `:::define` block does not declare, renders as a `[define error]` marker whose `title` names the problem; a definition that fails is skipped. `get()` calls fail unless you pass a fetcher or responses (from Rust, a `Fetcher`). URLs must use https and point to a public host, and a document can read at most 10 URLs. The fetcher functions find the URLs by evaluating the document, fetch the new ones in parallel, and evaluate again until no new URL appears, so URLs built from variables or behind conditionals are found too; each URL is fetched once per call.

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
