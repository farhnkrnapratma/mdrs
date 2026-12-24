# Browsers and WebAssembly

In a browser, `@mdrs/core` runs the same Rust renderer compiled to WebAssembly. The functions and their results are the same as in Node.js.

## Through a bundler

Bundlers that honour the `browser` export condition (Vite, webpack, esbuild, Rollup with the node-resolve plugin) pick the WebAssembly build for a plain import:

```ts
import { renderMarkdown } from "@mdrs/core";

preview.innerHTML = renderMarkdown(source);
```

That entry point loads the module with a top-level `await` before your code runs, so the functions are ready as soon as the import resolves. The module is large (about 1.8 MB gzipped), so this suits pages where rendering is the main job, such as an editor.

## Loading on demand

To download the module only when it is needed, import from `@mdrs/core/lazy` and call `load()` first:

```ts
import { load, renderMarkdown } from "@mdrs/core/lazy";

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

Node.js cannot fetch the module from a `file:` URL. There, use the native `@mdrs/core`, or pass the bytes: `load(readFileSync(fileURLToPath(import.meta.resolve("@mdrs/core/wasm"))))`.

The module file itself is exported as `@mdrs/core/wasm`, so a bundler can emit it as an asset:

```ts
import { load } from "@mdrs/core/lazy";
import wasmUrl from "@mdrs/core/wasm?url"; // Vite's syntax for "the URL of this file"

await load(wasmUrl);
```

## Only sanitizing HTML

A page that cleans HTML but renders no Markdown can load a much smaller module (about 28 KB gzipped) from `@mdrs/core/sanitize`. It exports `sanitizeHtml`, `sanitizeUrl` and `decodeHtmlEntities`, which behave exactly as in the full module:

```ts
import { load, sanitizeHtml } from "@mdrs/core/sanitize";

await load();
comment.innerHTML = sanitizeHtml(untrustedHtml);
```

Its module file is `@mdrs/core/sanitize/wasm`. The modules are independent, so a page that loads both downloads their shared code twice.

## Cloudflare Workers and other edge runtimes

Runtimes that import WebAssembly as a module, rather than fetching it, take the compiled module directly:

```ts
import { load, renderMarkdown } from "@mdrs/core/lazy";
import wasm from "@mdrs/core/wasm";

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

`@mdrs/core/language` exposes the language server's analysis (diagnostics, completion, hover) as a third, smaller module, and `@mdrs/core/highlight` a highlight.js grammar for MDRS. Both are described in [Language server](../03-language-server.md#library).
