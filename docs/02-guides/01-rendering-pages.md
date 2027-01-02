# Rendering pages

`renderMarkdown` is enough for a comment or a preview. A page on a site usually needs three more things: ids on its headings, a table of contents, and links that open in the right place. `prepareMarkdownPage` does all three.

## Prerequisites

- `@mdrs/mdrs` [installed](../01-getting-started/01-installation.md) in a Node.js or Bun project, or the WebAssembly build in a bundler.
- A page or template to put the HTML in.

## Render a page

```ts
import { prepareMarkdownPage } from "@mdrs/mdrs";

const source = `# Guide

## Install

See [usage](#usage).

## Usage

[Our blog](https://example.com/blog) and [CommonMark](https://commonmark.org).`;

const { html, headings } = prepareMarkdownPage(source, {
  internalOrigins: ["https://example.com"],
});
```

`headings` is:

```json
[
  { "id": "mdrs-install", "text": "Install", "level": 2 },
  { "id": "mdrs-usage", "text": "Usage", "level": 2 }
]
```

## Heading ids

Every heading gets an id made from its text with the `mdrs-` prefix: `## Install` becomes `<h2 id="mdrs-install">`. The text is slugged the way GitHub does it, so `## Raw <details>` becomes `mdrs-raw-details` and `## Café` becomes `mdrs-café`; a link that works in a README on GitHub works here with the prefix ([Heading IDs](../04-syntax/01-markdown/01-paragraphs-and-headings.md#heading-ids)). A heading with no usable text falls back to `mdrs-heading-<n>`, and repeated text gets a numeric suffix.

Links within the document are rewritten to match, so `[usage](#usage)` points to `#mdrs-usage`. The prefix keeps the ids from clashing with the rest of your page. To make `example.com/guide#usage` (without the prefix) scroll to the heading too, add the hash enhancer from `@docvelte/dom`, or map the hash yourself ([Styling](../04-syntax/03-reference/03-styling.md#heading-ids-and-links)).

## A table of contents

`headings` lists the headings from level 2 down, in document order. The level-1 heading is the page title and is left out. Each entry has the `id` to link to, the `text`, and the `level`.

`text` keeps inline markup such as `<code>`, and entities in it are decoded, so it is **not** safe HTML. Insert it as text, or pass it through `sanitizeHtml` before inserting it as HTML:

```ts
import { sanitizeHtml } from "@mdrs/mdrs";

const toc = headings
  .map((h) => `<li class="level-${h.level}"><a href="#${h.id}">${sanitizeHtml(h.text)}</a></li>`)
  .join("");
```

## Internal and external links

A link to another site gets `target="_blank"`, `rel="noopener noreferrer"`, the class `mdrs-external-link` and a small arrow icon. Relative links (`/about`, `../guide`) and links within the page stay as they are.

`internalOrigins` lists the origins that count as your own site, so absolute links to them also stay in the same tab. Only the origin (`scheme://host:port`) of each entry is compared: `https://example.com/docs` matches every link on `https://example.com`.

## Styling the output

The HTML has no inline styling or utility classes. Wrap it in an element with the class `mdrs`, and style it with:

- `mdrs.css` from `@docvelte/dom`, the default stylesheet, set in the lowest cascade layer so your own CSS wins; or
- your own CSS, written against the class contract in [Styling](../04-syntax/03-reference/03-styling.md).

Math needs the KaTeX stylesheet, and code highlighting a highlight.js theme. Mermaid diagrams are already drawn to inline SVG and follow the `--pelers-*` CSS variables ([Output](../05-reference/04-output.md)).

## Interactive parts

Tabs, copy buttons, charts and the heading anchors need a little JavaScript in the browser. `@docvelte/dom` from [docvelte](https://github.com/farhnkrnapratma/docvelte) provides those enhancers. Without them the first panel of each tab group is shown and the others keep their `hidden` attribute, and a chart stays a placeholder.

## Building the steps yourself

`prepareMarkdownPage` runs these steps on the rendered HTML. They are also exported, for HTML you render or edit yourself:

| Function | Does |
| --- | --- |
| `injectHeadingIds(html)` | Adds the `mdrs-` ids to headings |
| `prefixHashLinks(html)` | Rewrites `#section` links to `#mdrs-section` |
| `extractHeadings(html)` | Returns the headings list |

## Troubleshooting

| Problem | Fix |
| --- | --- |
| Links to headings do not scroll | Heading ids carry the `mdrs-` prefix. `prepareMarkdownPage` rewrites links inside the document; links from elsewhere need the prefix, or the hash enhancer from `@docvelte/dom` |
| The output has no styling | Wrap the HTML in `<div class="mdrs">` and load `mdrs.css` from `@docvelte/dom`, or your own stylesheet |
| Tabs and copy buttons do nothing | Run the enhancers from `@docvelte/dom` in the browser after inserting the HTML |
| My own classes or ids disappeared from raw HTML | The sanitizer keeps only `mdrs-*` and a few third-party classes, and ids that start with `mdrs-`. Style the generated classes instead |

More problems and fixes are in [Troubleshooting](../05-reference/07-troubleshooting.md).

## Next steps

- [Live data](02-live-data.md): read values from JSON APIs in a document.
- [Storing rendered HTML](04-storing-rendered-html.md): render once and serve many times.

## See also

- [Output](../05-reference/04-output.md)
- [Render options](../05-reference/03-render-options.md)
- [Styling](../04-syntax/03-reference/03-styling.md)

---

[← Guides](README.md) · [Documentation index](../README.md) · [Live data →](02-live-data.md)
