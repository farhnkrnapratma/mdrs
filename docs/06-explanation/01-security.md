# Security

MDRS is built to render documents written by people you do not fully trust: comments, user posts, imported files. This page describes what the renderer guarantees and what stays your job.

## What the renderer guarantees

- **Sanitized output.** `renderMarkdown`, `prepareMarkdownPage` and their variants pass the HTML through an allowlist sanitizer as the last step. Raw HTML in a document is cut down to a fixed set of elements and attributes; `<script>`, `<style>`, forms and inputs, event handlers (`on*`) and every element not on the list are removed. The full list is in [Raw HTML](../04-syntax/01-markdown/08-raw-html.md).
- **Safe URLs.** Link, image and media URLs must be `http`, `https`, `mailto`, `tel` or relative. `javascript:`, `data:` and other schemes are dropped.
- **No page takeover.** Classes outside the `mdrs` and third-party namespaces are removed, so a document cannot reuse your site's utility classes (`fixed inset-0` loses both), and ids must start with `mdrs-`, so a document cannot shadow your page's ids.
- **Limited embeds.** `iframe` is only kept for YouTube and CodePen embed URLs.
- **New tabs without `window.opener`.** Every `target="_blank"` link gets `rel="noopener noreferrer"`.
- **No network access.** Rendering never makes a request. `get()` calls go to a fetcher you provide, and icons are embedded.
- **Bounded work.** Documents, output, nesting and `get()` calls have [limits](../05-reference/06-limits.md), and rendering time grows in proportion to the input, so a hostile document cannot make a render hang.

## What stays your job

- **Keep the sanitizer on.** `renderMarkdownUnsafe` skips it. Use it only for trusted input, or run `sanitizeHtml` on the result after your own processing.
- **Treat heading text as text.** `HeadingItem.text` has entities decoded and keeps some tags; escape it or pass it through `sanitizeHtml` before inserting it as HTML ([Rendering pages](../02-guides/01-rendering-pages.md#a-table-of-contents)).
- **Guard the fetcher.** The renderer only lets `https` URLs to public host names through, but a public name can resolve to a private address and a server can redirect. A fetcher on your server must resolve the name, refuse private addresses, refuse redirects and limit time and size ([Live data](../02-guides/02-live-data.md#a-safe-fetcher-on-a-server)).
- **Set a Content Security Policy.** The output needs no inline scripts. It does use inline `style` attributes (KaTeX layout and pelers SVG), so `style-src` must allow them, or leave math and diagrams out.
- **Limit the input you accept.** The renderer refuses documents over 500,000 characters, but your server should cap request sizes before that.
- **Load the CSS and scripts you trust.** The output relies on your stylesheet and on `@docvelte/dom` for interactive parts; it never loads anything itself.

## Reporting a vulnerability

See [SECURITY.md](https://github.com/farhnkrnapratma/mdrs/blob/main/SECURITY.md) in the repository.

## See also

- [Limits](../05-reference/06-limits.md)
- [Raw HTML](../04-syntax/01-markdown/08-raw-html.md)
- [Live data](../02-guides/02-live-data.md)

---

[← Explanation](README.md) · [Documentation index](../README.md) · [Compatibility →](02-compatibility.md)
