# Storing rendered HTML

Rendering is fast, but a site that serves the same document many times can render it once, when it is saved, and serve the stored HTML. Three things decide when a stored render must be refreshed: the renderer version, live data, and your own options.

## Render when saving

```ts
import { RENDER_VERSION, prepareMarkdownPageWithFetcher, usesLiveData, validateDefineForSave } from "@mdrs/core";

async function save(id: string, source: string) {
  const check = await validateDefineForSave(source, fetchJson);
  if (!check.ok) return { errors: check.errors };

  const page = await prepareMarkdownPageWithFetcher(source, fetchJson, {
    internalOrigins: ["https://example.com"],
  });
  await db.put(id, {
    source,
    html: page.html,
    headings: page.headings,
    renderVersion: RENDER_VERSION,
    live: usesLiveData(source),
    renderedAt: Date.now(),
  });
  return { ok: true };
}
```

`fetchJson` is the server-side fetcher from [Live data](02-live-data.md#a-safe-fetcher-on-a-server). Always keep the source: it is the only way to render again.

## The render version

`RENDER_VERSION` is a number that changes whenever the renderer produces different HTML for the same source: a syntax change, a fix in the output, a new sanitizer rule. Stamp each stored render with it, and render again when the stamp differs from the version you are running:

```ts
function isStale(row: { renderVersion: number }): boolean {
  return row.renderVersion !== RENDER_VERSION;
}
```

Re-render lazily, when a page is requested, or in a background job after you upgrade `@mdrs/core`.

## Live data

A document that calls `get()` shows the data as it was when it was rendered. `usesLiveData(source)` is `true` for such documents: a `get()` call inside an active `:::define` block or in a `:::if` condition. Render those again on a schedule that suits the data, or on each request with stored or cached responses.

## Your own options

`internalOrigins` and `diagrams` change the output too. If you change them, render the stored documents again.

## Sanitizing

`renderMarkdown` and `prepareMarkdownPage` return sanitized HTML, which is safe to store and serve as it is. If you post-process the HTML, do it on the output of `renderMarkdownUnsafe` and pass the result through `sanitizeHtml` before storing it, so nothing your step adds escapes the allowlist. Running `sanitizeHtml` over already sanitized output leaves it unchanged.
