# Browsers and WebAssembly

In a browser, `@mdrs/mdrs` runs the same Rust renderer compiled to WebAssembly. The functions and their results are the same as in Node.js.

## Prerequisites

- `@mdrs/mdrs` [installed](../01-getting-started/01-installation.md).
- A bundler that supports the `browser` export condition and `.wasm` assets, such as Vite, or a runtime that runs WebAssembly.

## Through a bundler

Bundlers that honor the `browser` export condition (Vite, webpack, esbuild, Rollup with the node-resolve plugin) pick the WebAssembly build for a plain import:

```ts
import { renderMarkdown } from "@mdrs/mdrs";

preview.innerHTML = renderMarkdown(source);
```

That entry point loads the module with a top-level `await` before your code runs, so the functions are ready as soon as the import resolves. The module is large (about 1.8 MB gzipped), so this suits pages where rendering is the main job, such as an editor.

## Loading on demand

To download the module only when it is needed, import from `@mdrs/mdrs/lazy` and call `load()` first:

```ts
import { load, renderMarkdown } from "@mdrs/mdrs/lazy";

button.addEventListener("click", async () => {
  await load();
  preview.innerHTML = renderMarkdown(source);
});
```

`load()` instantiates the module once; later calls return the same promise, and a failed load can be retried. Call it before any other function: until it resolves, the module is not there.

By default `load()` fetches the module from the package's own `wasm/` folder. Pass a source to load it from somewhere else:

| `load(source)` with | Does |
| --- | --- |
| nothing | Fetches `wasm/mdrs_bg.wasm` from the package |
| a URL or a string | Fetches the module from that address |
| a `Response` or a promise of one | Reads the module from it, for example from your own `fetch` |
| `ArrayBuffer` or typed-array bytes | Compiles those bytes |
| a `WebAssembly.Module` | Instantiates an already compiled module |

Node.js cannot fetch the module from a `file:` URL. There, use the native `@mdrs/mdrs`, or pass the bytes: `load(readFileSync(fileURLToPath(import.meta.resolve("@mdrs/mdrs/wasm"))))`.

The module file itself is exported as `@mdrs/mdrs/wasm`, so a bundler can emit it as an asset:

```ts
import { load } from "@mdrs/mdrs/lazy";
import wasmUrl from "@mdrs/mdrs/wasm?url"; // Vite's syntax for "the URL of this file"

await load(wasmUrl);
```

## Only sanitizing HTML

A page that cleans HTML but renders no Markdown can load a much smaller module (about 28 KB gzipped) from `@mdrs/mdrs/sanitize`. It exports `sanitizeHtml`, `sanitizeUrl` and `decodeHtmlEntities`, which behave exactly as in the full module:

```ts
import { load, sanitizeHtml } from "@mdrs/mdrs/sanitize";

await load();
comment.innerHTML = sanitizeHtml(untrustedHtml);
```

Its module file is `@mdrs/mdrs/sanitize/wasm`. The modules are independent, so a page that loads both downloads their shared code twice.

## Cloudflare Workers and other edge runtimes

Runtimes that import WebAssembly as a module, rather than fetching it, take the compiled module directly:

```ts
import { load, renderMarkdown } from "@mdrs/mdrs/lazy";
import wasm from "@mdrs/mdrs/wasm";

await load(wasm);

export default {
  async fetch(request: Request): Promise<Response> {
    const html = renderMarkdown(await request.text());
    return new Response(html, { headers: { "content-type": "text/html; charset=utf-8" } });
  },
};
```

The [MCP server](07-ai-assistants.md) runs this way on Cloudflare Workers.

## Editor features in the browser

`@mdrs/mdrs/language` exposes the language server's analysis (diagnostics, completion, hover) as a third, smaller module, and `@mdrs/mdrs/highlight` a highlight.js grammar for MDRS. Both are described in [Language server](../03-language-server.md#library).

## Troubleshooting

| Problem | Fix |
| --- | --- |
| `load()` fails in Node.js | Node.js cannot fetch the module from a `file:` URL. Use the native `@mdrs/mdrs`, or pass the module bytes to `load()` |
| The bundle is large | The full module is about 1.8 MB gzipped. Load it on demand with `@mdrs/mdrs/lazy`, or use `@mdrs/mdrs/sanitize` if you only clean HTML |
| A render throws before `load()` finished | With `@mdrs/mdrs/lazy`, `await load()` before the first render |

More problems and fixes are in [Troubleshooting](../05-reference/07-troubleshooting.md).

## Next steps

- [Storing rendered HTML](04-storing-rendered-html.md): avoid rendering in the browser at all.
- [Language server](../03-language-server.md#library): run diagnostics and completion in a browser editor.

## See also

- [JavaScript API: Entry points](../05-reference/01-javascript-api.md#entry-points)
- [Compatibility: Runtimes](../06-explanation/02-compatibility.md#runtimes)

---

[← Live data](02-live-data.md) · [Documentation index](../README.md) · [Storing rendered HTML →](04-storing-rendered-html.md)
