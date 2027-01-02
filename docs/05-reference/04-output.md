# Output

What the HTML returned by `renderMarkdown` and `prepareMarkdownPage` contains.

## Sanitized

The output has passed through the allowlist sanitizer: raw HTML is reduced to a safe set of elements and attributes, event handlers and `<script>` are removed, and URLs with schemes other than `http`, `https`, `mailto` and `tel` are dropped. Running `sanitizeHtml` over the output again leaves it unchanged. [Security](../06-explanation/01-security.md) lists the rules.

## Classes, ids and data attributes

Everything the renderer generates is in the `mdrs` namespace: classes `mdrs-<block>`, `mdrs-<block>-<part>` and `mdrs-<block>--<variant>`, ids `mdrs-<slug>`, and data attributes `data-mdrs-<name>`. The only other classes kept are the third-party ones the output relies on: `katex*`, `hljs*`, `language-*`, `bi` and `bi-*`, and the classes inside pelers SVG. The full contract and the class of every block are in [Styling](../04-syntax/03-reference/03-styling.md).

## Math

Math is typeset to KaTeX HTML at render time, with MathML for screen readers. Load the KaTeX stylesheet (and its fonts) on the page; no KaTeX JavaScript is needed. See [Math](../04-syntax/02-extensions/10-math.md).

## Diagrams

A ```` ```mermaid ```` block is drawn to inline SVG by [pelers](https://github.com/farhnkrnapratma/pelers):

```html
<div class="mdrs-mermaid mdrs-mermaid--static">
  <div class="mdrs-mermaid-display"><svg class="pelers pelers-flowchart" …>…</svg></div>
  …
</div>
```

The SVG takes its colors, font and corner radius from `--pelers-*` CSS variables, so it follows a light or dark theme. It is already in sanitizer form: inside `<svg>` the sanitizer keeps the elements, presentation attributes, classes and `style` declarations pelers uses, and `url(…)` only when it points at an `#mdrs-…` id.

A diagram pelers cannot draw, and every diagram when the [`diagrams` option](03-render-options.md#diagrams) is `"placeholder"`, becomes a placeholder that carries the URL-encoded source for a browser-side renderer:

```html
<div class="mdrs-mermaid">
  <div class="mdrs-mermaid-display"><div class="mdrs-mermaid-loading">…Rendering diagram…</div></div>
  <div class="mdrs-mermaid-source" hidden data-mdrs-source="flowchart%20LR%0AA--%3EB"></div>
</div>
```

## Charts

A ```` ```chart ```` block is always a placeholder holding the chart spec. A browser script draws it; `@docvelte/dom` does. See [Diagrams and charts](../04-syntax/02-extensions/11-diagrams-and-charts.md).

## Icons

`icon="…"` on a callout or tab draws a [Lucide](https://lucide.dev) icon as inline SVG, or a [Bootstrap Icons](https://icons.getbootstrap.com) `<i class="bi bi-…">` element when Lucide has no icon of that name. Bootstrap icons need the Bootstrap Icons font stylesheet on the page. Prefix the name with `lucide-` or `bi-` to pick a set. Both sets are embedded in the renderer (Lucide 1.90.0 under ISC, Bootstrap Icons 1.13.2 under MIT), so rendering needs no network access.

## Links

Absolute links to other sites get `target="_blank"`, `rel="noopener noreferrer"`, the class `mdrs-external-link` and an arrow icon ([Render options](03-render-options.md#internalorigins)).

## Errors in a document

A problem inside a document never stops the render. It shows up in place:

| Problem | Output |
| --- | --- |
| An invalid `${…}` expression or an undefined variable | `<span class="mdrs-define-error" title="'name' is undefined">[define error]</span>` |
| A misused directive, such as `:::tabs` without a `::tab` | `<span class="mdrs-define-error">:::tabs requires at least one ::tab</span>` |
| An unknown directive | The line stays as plain text |

Style `.mdrs-define-error` so authors notice it, or check documents before saving them with `validateDefineForSave` and the [language server](../03-language-server.md).

## Stability

The output can change between versions. `RENDER_VERSION` changes whenever it does ([Storing rendered HTML](../02-guides/04-storing-rendered-html.md)).

## See also

- [Styling](../04-syntax/03-reference/03-styling.md)
- [Security](../06-explanation/01-security.md)

---

[← Render options](03-render-options.md) · [Documentation index](../README.md) · [Command line →](05-command-line.md)
