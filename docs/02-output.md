# Output

The HTML is sanitized: raw HTML is reduced to a safe subset, event handlers are stripped and unsafe URLs are removed. Generated classes start with `mdrs-`. Math is typeset to KaTeX HTML. Mermaid diagrams are drawn to inline SVG by [pelers](https://github.com/farhnkrnapratma/pelers), themeable through its `--pelers-*` CSS variables. The SVG is already in sanitizer form, so running `sanitizeHtml` over the rendered HTML again leaves it unchanged; inside `<svg>` the sanitizer keeps the elements, presentation attributes, classes and `style` declarations pelers uses, and `url(…)` only when it points at an `#mdrs-…` id in the document; a diagram pelers cannot draw, and every diagram when `diagrams` is `"placeholder"`, is emitted as a placeholder that carries its source. Charts are always placeholders for a browser-side script.

## Icons

`icon="…"` on a callout or tab draws a [Lucide](https://lucide.dev) icon as inline SVG, or a [Bootstrap Icons](https://icons.getbootstrap.com) `<i class="bi bi-…">` element when Lucide has no icon of that name; the Bootstrap Icons font stylesheet must be loaded for those. Prefix the name with `lucide-` or `bi-` to pick one set. Both sets are embedded in the renderer (Lucide 1.90.0 under ISC, Bootstrap Icons 1.13.2 under MIT), so rendering needs no network access.

## Compatibility

The Rust renderer is a port of the TypeScript engine described in the syntax guide, and every example in the syntax guide and the showcase document renders to the same HTML in both. `get(url, path)` is answered by a Rust `Fetcher`, or from JavaScript by an async fetcher or a map of responses (see [Usage](01-usage.md)).
