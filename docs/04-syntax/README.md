# MDRS

**MDRS (Markdown Rich Syntax)** is a superset of Markdown. It is plain Markdown with extra syntax on top: directives (`:::note`, `:::tabs`, …), math, diagrams, charts, references and document variables.

|  |  |
| --- | --- |
| Language | MDRS, short for Markdown Rich Syntax ("md + rs", in the way MDX is "md + jsx") |
| File extension | `.mdrs` |
| Reference implementation | The Rust renderer in this repository: the crate [`mdrs`](https://crates.io/crates/mdrs), and the npm package [`@mdrs/mdrs`](https://www.npmjs.com/package/@mdrs/mdrs), which runs it as a native addon in Node.js and Bun and as WebAssembly in browsers ([Installation](../01-getting-started/01-installation.md)). `src/markdown.rs` runs the pipeline, one module per syntax sits next to it, and `src/define/` holds the variable language |
| Browser side | `@docvelte/dom`, from [docvelte](https://github.com/farhnkrnapratma/docvelte): enhancers for copy buttons, tabs and charts |

## Design goal: a drop-in superset

A document written in plain Markdown renders with MDRS exactly as it does with any CommonMark renderer. The extra syntax only kicks in where plain Markdown has no meaning of its own, or where a document opts in: `${…}` interpolation, for example, needs a `:::define` block. [Compatibility](03-reference/01-compatibility.md) lists how plain Markdown is kept as written, and the few deliberate extensions.

Every class and ID MDRS generates starts with `mdrs`, and the default look lives in one stylesheet, so each site can restyle the output ([Styling](03-reference/03-styling.md)).

## Reading the examples

Examples are fenced as `mdrs`. Examples that deliberately show an error are fenced as `mdrs error`. Rendered output is shown as trimmed HTML. For a complete document that uses every feature, see [SHOWCASE.md](SHOWCASE.md).

Every `mdrs` example on these pages, and the showcase, is rendered by the Rust renderer in the test suite: `bun run gen:fixtures` stores the output in `tests/fixtures/render.json`, and `cargo test` checks that the renderer still produces it.

## A taste

```mdrs
:::define
project: "MDRS"
stable: false
:::

# Hello from ${project}

Plain **Markdown** works as usual, with [links](https://commonmark.org) and `code`.

:::tip
Directives open with `:::name` and close with a bare `:::`.
:::

${if !stable}This build is a preview.${endif}

Inline math: $$ e^{i\pi} + 1 = 0 $$
```

This renders a heading "Hello from MDRS", a normal paragraph, a green "Tip" callout, the sentence "This build is a preview." (because `stable` is `false`) and Euler's identity typeset by KaTeX.

## Pages

The docs start with the Markdown you already know, then cover what MDRS adds.

### Part 1: standard Markdown

| Page | Covers |
| --- | --- |
| [Paragraphs and headings](01-markdown/01-paragraphs-and-headings.md) | Paragraphs, line breaks, headings, heading IDs, table of contents, thematic breaks |
| [Emphasis and inline text](01-markdown/02-emphasis-and-inline.md) | Bold, italic, strikethrough, escapes, entities, inline HTML |
| [Links and images](01-markdown/03-links-and-images.md) | Inline, reference and autolinks, URL safety, external links, images |
| [Lists](01-markdown/04-lists.md) | Bulleted, numbered and nested lists, task lists |
| [Blockquotes and tables](01-markdown/05-blockquotes-and-tables.md) | Quotes, tables and alignment |
| [Code](01-markdown/06-code.md) | Code spans, fenced and indented code blocks, syntax highlighting |
| [Footnotes](01-markdown/07-footnotes.md) | Footnotes and back-links |
| [Raw HTML](01-markdown/08-raw-html.md) | Which HTML survives the sanitizer |

### Part 2: MDRS extensions

| Page | Covers |
| --- | --- |
| [Frontmatter](02-extensions/01-frontmatter.md) | YAML metadata at the top of a document |
| [Directives](02-extensions/02-directives.md) | The `:::` grammar every block extension shares |
| [Callouts](02-extensions/03-callouts.md) | `:::note`, `:::tip`, `:::important`, `:::warning`, `:::caution`, `:::callout`, icons |
| [Details](02-extensions/04-details.md) | Collapsible `:::details` sections |
| [Tabs and snippets](02-extensions/05-tabs-and-snippets.md) | `:::tabs`, `:::snippets` and `::tab` |
| [Steps](02-extensions/06-steps.md) | Numbered timelines with `:::steps` |
| [Code blocks](02-extensions/07-code-blocks.md) | `filename=`, `mark=`, diffs, command blocks, reader controls |
| [Task states](02-extensions/08-task-states.md) | Seven checkbox states instead of two |
| [Media and embeds](02-extensions/09-media-and-embeds.md) | Video, AVIF images, YouTube and CodePen embeds |
| [Math](02-extensions/10-math.md) | Inline `$$ … $$` and `:::math` blocks |
| [Diagrams and charts](02-extensions/11-diagrams-and-charts.md) | Mermaid and chart fences |
| [References](02-extensions/12-references.md) | A bibliography block for footnotes |
| [Variables](02-extensions/13-variables.md) | `:::define`, strings, expressions, the ternary and `${…}` |
| [Live data](02-extensions/14-live-data.md) | `get(url, path)`: one value from a JSON API in any expression |
| [Conditionals](02-extensions/16-conditionals.md) | `:::if` blocks and inline `${if}` |
| [Escaping](02-extensions/15-escaping.md) | Writing MDRS syntax literally, `\${`, `:::literal` |

### Part 3: reference

| Page | Covers |
| --- | --- |
| [Compatibility](03-reference/01-compatibility.md) | How MDRS stays a drop-in superset of Markdown |
| [Rendering pipeline](03-reference/02-rendering-pipeline.md) | Stage order, public functions, limits, where MDRS is used |
| [Styling](03-reference/03-styling.md) | The `mdrs-*` class and ID contract, the default stylesheet, theming |
| [Roadmap](03-reference/04-roadmap.md) | The name, the packages, what is planned |

## Cheat sheet

````mdrs
---
title: Optional YAML frontmatter, first line only
tags: [mdrs]
---

:::note
Also :::tip, :::important, :::warning and :::caution.
:::

:::callout title="Changelog" icon="rocket"
Custom callout. `title` is required, `icon` is optional.
:::

:::details summary="Click to expand"
Collapsible content.
:::

:::tabs
::tab label="One" icon="zap"
Any Markdown.
::
::tab label="Two"
More Markdown.
::
:::

:::snippets key="pm"
::tab label="bun" icon="terminal"
```sh
bun add katex
```
::
:::

:::steps
1. First
2. Second
:::

:::embed url="https://youtu.be/VIDEO_ID"

- [*] In progress, also [/] [-] [!] [?]

Inline $$ a^2 + b^2 = c^2 $$ and a block:

:::math
\int_{-\infty}^{\infty} e^{-x^2} \, dx = \sqrt{\pi}
:::

A claim[^source].

:::references
[^source]: Source description.

:::

```python filename="main.py" mark=1,3..4
print("one")
print("two")
print("three")
print("four")
```
````

Source: `src/markdown.rs`, `src/define/`.

---

[← Language server](../03-language-server.md) · [Documentation index](../README.md) · [Paragraphs and headings →](01-markdown/01-paragraphs-and-headings.md)
