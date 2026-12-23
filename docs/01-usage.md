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

Rendering:

| Function                                          | Returns                                                                                                       |
| ------------------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| `renderMarkdown(source, options?)`                | Sanitized HTML                                                                                                |
| `prepareMarkdownPage(source, options?)`           | `{ html, headings }`: HTML with heading ids, and the headings for a table of contents                         |
| `resolveDefines(source)`                          | The source with `:::define` variables, conditionals and `${…}` expressions resolved                           |
| `renderMarkdownUnsafe(source, options?)`          | HTML without the final sanitizing pass; only for trusted input or before your own `sanitizeHtml`              |
| `…WithFetcher(source, fetcher, options?)`         | A promise of the same, reading each `get()` URL through an async `(url) => json` fetcher                      |
| `…WithResponses(source, responsesJson, options?)` | The same, synchronously, from a JSON object mapping each `get()` URL to `{ "data": … }` or `{ "error": "…" }` |
| `getUrls(source, responsesJson)`                  | The `get()` URLs the document reaches with those responses                                                    |

Every rendering function has a `WithFetcher` and a `WithResponses` form, for example `renderMarkdownUnsafeWithFetcher`.

Checking and storing documents:

| Function                                 | Returns                                                                                                                                                                                  |
| ---------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `validateDefineForSave(source, fetcher)` | A promise of `{ ok, errors }`; it evaluates every branch, so it reports problems a render would only show as markers. Each error has a `message` and, for a `:::define` entry, its `key` |
| `extractDefineBlock(source)`             | `{ raw, body, errors }`: the leading `:::define` entries (`null` without a block), the rest, and placement errors                                                                        |
| `usesLiveData(source)`                   | Whether the document calls `get()`, so a stored render goes stale                                                                                                                        |
| `checkGetUrl(url)`                       | The normalized URL when `get()` may read it; otherwise it throws a `DefineError`                                                                                                         |
| `DefineError`, `unavailableFetcher()`    | The error class for `:::define` problems (with an optional `key`), and a fetcher that rejects every call                                                                                 |
| `RENDER_VERSION`, `MAX_DOCUMENT_LENGTH`  | The output version, which changes whenever the same document renders differently, and the input limit                                                                                    |

Frontmatter, headings and text:

| Function                                                                   | Returns                                                                                                                              |
| -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| `extractFrontmatter(source)`                                               | `{ data, body, error? }`: the YAML mapping (YAML 1.2 core schema), the rest of the document, and why invalid frontmatter was ignored |
| `importPostDocument(text)`                                                 | `{ title?, excerpt?, tags?, body, ignored, error? }` read from a document's frontmatter                                              |
| `injectHeadingIds(html)`, `prefixHashLinks(html)`, `extractHeadings(html)` | The steps `prepareMarkdownPage` runs on rendered HTML                                                                                |
| `sanitizeHtml(html)`, `sanitizeUrl(url)`                                   | HTML cut down to the MDRS allowlist, and the URL when its scheme is allowed (otherwise `null`)                                       |
| `markdownToPlainText(source)`, `decodeHtmlEntities(text)`                  | Text for excerpts and search, and text with common entities decoded                                                                  |
| `isMdrsPath(path)`, `FILE_EXTENSION`                                       | Whether a path ends in `.mdrs`, and the extension itself                                                                             |

A heading's `text` keeps inline tags such as `<code>` and has entities decoded, so it is not safe HTML: escape it or pass it through `sanitizeHtml` before inserting it as HTML.

`internalOrigins` lists origins whose links open in the same tab; other links get `target="_blank"`. `diagrams` is `"pelers"` (the default) to draw Mermaid diagrams to inline SVG, or `"placeholder"` to leave them for a browser-side renderer. An invalid expression, such as a variable a `:::define` block does not declare, renders as a `[define error]` marker whose `title` names the problem; a definition that fails is skipped. `get()` calls fail unless you pass a fetcher or responses (from Rust, a `Fetcher`). URLs must use https and point to a public host, and a document can read at most 10 URLs. That check reads only the URL text: a public name can still resolve to a private address, so a fetcher that runs on a server must resolve the name itself, refuse loopback, private, link-local and carrier-grade NAT (`100.64.0.0/10`) addresses, and not follow redirects (or check each redirect target the same way). The fetcher functions find the URLs by evaluating the document, fetch the new ones in parallel, and evaluate again until no new URL appears, so URLs built from variables or behind conditionals are found too; each URL is fetched once per call.

## Browsers

Bundlers pick the WebAssembly build through the package's `browser` export, which loads the module before your code runs. To load it on demand, import from `@mdrs/core/lazy` and call `load()` first:

```ts
import { load, renderMarkdown } from "@mdrs/core/lazy";

await load(); // or load(source): a URL, a Response, the bytes or a compiled WebAssembly.Module
renderMarkdown("# Hello");
```

The module file itself is exported as `@mdrs/core/wasm`, for runtimes such as Cloudflare Workers that need to import it as a module.

Pages that only clean HTML, and render no Markdown, can load the much smaller sanitizer module instead (about 28 KB gzipped, against about 1.8 MB for the full one). It exports `sanitizeHtml`, `sanitizeUrl` and `decodeHtmlEntities`, which behave exactly as in the full module:

```ts
import { load, sanitizeHtml } from "@mdrs/core/sanitize";

await load();
sanitizeHtml(html);
```

Its module file is exported as `@mdrs/core/sanitize/wasm`. Each module is self-contained, so a page that loads both downloads their shared code twice.

## Rust

```rust
use mdrs::{RenderOptions, prepare_markdown_page, render_markdown};

let html = render_markdown("# Hello\n\nA **rich** document.")?;
let page = prepare_markdown_page("# Hello", &RenderOptions::default())?;
```

The Rust API mirrors the JavaScript one with snake_case names. Documents are limited to 500,000 UTF-16 code units of input (the JavaScript string length) and 2,000,000 of output.
