# JavaScript API

This page lists every export of `@mdrs/core` and its entry points, with signatures and types. For how to use them, see the [guides](../02-guides/README.md).

## Entry points

| Import | Runs on | Notes |
| --- | --- | --- |
| `@mdrs/core` | Node.js and Bun: native addon. Browsers (the `browser` condition): WebAssembly, loaded with top-level `await` | The full API |
| `@mdrs/core/lazy` | Anywhere, WebAssembly | The full API plus `load()`; call `load()` first |
| `@mdrs/core/sanitize` | Anywhere, WebAssembly (about 28 KB gzipped) | `sanitizeHtml`, `sanitizeUrl`, `decodeHtmlEntities` and `load()` |
| `@mdrs/core/language` | Anywhere, WebAssembly | The editor analysis ([Language server](../03-language-server.md#library)) |
| `@mdrs/core/highlight` | Anywhere | A highlight.js grammar for MDRS |
| `@mdrs/core/wasm`, `@mdrs/core/sanitize/wasm`, `@mdrs/core/language/wasm` | | The WebAssembly module files |

Every function is synchronous unless its name ends in `WithFetcher` or it is `validateDefineForSave`; those return promises.

## Rendering

```ts
renderMarkdown(markdown: string, options?: RenderOptions): string
renderMarkdownWithResponses(markdown: string, responsesJson: string, options?: RenderOptions): string
renderMarkdownWithFetcher(markdown: string, fetcher: JsonFetcher, options?: RenderOptions): Promise<string>
```

Sanitized HTML. Throws an `Error` when the document is longer than `MAX_DOCUMENT_LENGTH`, the output is longer than 2,000,000 characters, or the document breaks a structural rule (two `:::references` blocks).

```ts
renderMarkdownUnsafe(markdown: string, options?: RenderOptions): string
renderMarkdownUnsafeWithResponses(markdown: string, responsesJson: string, options?: RenderOptions): string
renderMarkdownUnsafeWithFetcher(markdown: string, fetcher: JsonFetcher, options?: RenderOptions): Promise<string>
```

The same HTML without the final sanitizing pass. Use only for trusted input, or pass the result through `sanitizeHtml` after your own processing.

```ts
prepareMarkdownPage(markdown: string, options?: RenderOptions): PreparedMarkdownPage
prepareMarkdownPageWithResponses(markdown: string, responsesJson: string, options?: RenderOptions): PreparedMarkdownPage
prepareMarkdownPageWithFetcher(markdown: string, fetcher: JsonFetcher, options?: RenderOptions): Promise<PreparedMarkdownPage>
```

Sanitized HTML with `mdrs-` ids on headings and same-document links rewritten to them, plus the headings from level 2 down.

```ts
resolveDefines(markdown: string): string
resolveDefinesWithResponses(markdown: string, responsesJson: string): string
resolveDefinesWithFetcher(markdown: string, fetcher: JsonFetcher): Promise<string>
```

Markdown with the `:::define` block removed, conditionals resolved and `${…}` filled in. Code, escaped variables and `:::literal` blocks stay as written.

## Live data

```ts
getUrls(markdown: string, responsesJson: string): string[]
```

The `get()` URLs the document reaches with the given responses, in order. Pass `"{}"` for the URLs reachable without any data.

```ts
validateDefineForSave(markdown: string, fetcher: JsonFetcher): Promise<DefineValidation>
```

Evaluates every branch, fetching each URL with `fetcher`, and returns `{ ok, errors }`.

```ts
usesLiveData(markdown: string): boolean
```

Whether the document calls `get()` inside an active `:::define` block or in a `:::if` condition.

```ts
checkGetUrl(url: string): string
```

The normalized URL when `get()` may read it. Throws a `DefineError` otherwise: not https, credentials in the URL, or a host that is not public.

```ts
extractDefineBlock(markdown: string): DefineBlock
```

The leading `:::define` entries, the rest of the document, and placement errors (an empty block or a second block).

```ts
unavailableFetcher(): JsonFetcher
```

A fetcher that rejects every call with a `DefineError`.

## HTML

```ts
sanitizeHtml(html: string): string
sanitizeUrl(href: string): string | null
```

`sanitizeHtml` reduces HTML to the MDRS allowlist ([Security](../06-explanation/01-security.md)). `sanitizeUrl` returns the URL when its scheme is `http`, `https`, `mailto` or `tel`, or it is relative, and `null` otherwise.

```ts
injectHeadingIds(html: string): string
prefixHashLinks(html: string): string
extractHeadings(html: string): HeadingItem[]
```

The steps `prepareMarkdownPage` applies to rendered HTML.

## Text and frontmatter

```ts
extractFrontmatter(markdown: string): Frontmatter
importPostDocument(text: string): ImportedPost
markdownToPlainText(markdown: string): string
decodeHtmlEntities(text?: string | null): string
isMdrsPath(path: string): boolean
```

See [Frontmatter and imports](../02-guides/05-frontmatter-and-imports.md). `decodeHtmlEntities` returns `""` for `null`, `undefined` or an empty string.

## Constants and classes

| Export | Value |
| --- | --- |
| `RENDER_VERSION` | A number that changes whenever the same source renders to different HTML |
| `MAX_DOCUMENT_LENGTH` | `500000`, the longest accepted document in UTF-16 code units (a string's `length`) |
| `FILE_EXTENSION` | `"mdrs"` |
| `DefineError` | `class DefineError extends Error { key?: string }`, thrown by `checkGetUrl` and `unavailableFetcher` |

## Types

```ts
interface RenderOptions {
  internalOrigins?: readonly string[];
  diagrams?: "pelers" | "placeholder";
}

interface PreparedMarkdownPage {
  html: string;
  headings: HeadingItem[];
}

interface HeadingItem {
  id: string;     // "mdrs-install"
  text: string;   // inline tags kept, entities decoded: not safe HTML
  level: number;  // 2 to 6
}

type JsonFetcher = (url: string) => Promise<unknown>;

type Responses = Record<string, { data?: unknown; error?: string }>; // pass JSON.stringify(responses)

interface DefineValidation {
  ok: boolean;
  errors: DefineErrorInfo[];
}

interface DefineErrorInfo {
  message: string;
  key?: string; // the :::define entry, when there is one
}

interface DefineBlock {
  raw: string | null; // the entries, or null without a block
  body: string;
  errors: DefineErrorInfo[];
}

interface Frontmatter {
  data: Record<string, unknown> | null;
  body: string;
  error?: string;
}

interface ImportedPost {
  title?: string;
  excerpt?: string;
  tags?: string[];
  body: string;
  ignored: string[];
  error?: string;
}
```

`load(source?: WasmSource): Promise<void>` on the WebAssembly entry points takes a `WebAssembly.Module`, bytes, a `Response` or a promise of one, a `URL` or a string ([Browsers and WebAssembly](../02-guides/03-browsers-and-webassembly.md#loading-on-demand)).

## See also

- [Rust API](02-rust-api.md)
- [Render options](03-render-options.md)
- [Rendering pages](../02-guides/01-rendering-pages.md)

---

[← Reference](README.md) · [Documentation index](../README.md) · [Rust API →](02-rust-api.md)
