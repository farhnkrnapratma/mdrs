# MDRS syntax reference

Examples are fenced as `mdrs`. Each `##` section is one topic.

## Markdown

MDRS starts from standard Markdown: paragraphs, ATX and setext headings, emphasis, strikethrough (`~~x~~`), code spans, fenced and indented code, links (inline, reference, autolinks), images, lists, task lists, blockquotes, tables with alignment, footnotes (`[^id]`) and thematic breaks all behave as in any Markdown renderer.

- Headings get GitHub-style slug IDs from their text (`@mdrs/core` prefixes them with `mdrs-`); `##` to `####` feed the table of contents.
- Raw HTML is reduced to a safe subset: event handlers, `<script>`, `<style>`, `<iframe>` and unsafe URLs (`javascript:`, `data:` outside images) are removed.
- External links open in a new tab with `rel="noopener noreferrer"`.
- The one deliberate change to plain Markdown is the extra task states (see Task states).

## Frontmatter

A YAML mapping between `---` lines at the very top of the file. It never renders.

```mdrs
---
title: Shipping MDRS
excerpt: What changed when the engine became a drop-in superset.
tags: [mdrs, markdown]
---

# Shipping MDRS
```

- The opening `---` must be line 1 (a byte-order mark is allowed, a blank line is not). It closes at the next `---` or `...`.
- Invalid YAML, or YAML that is not a mapping, makes the block render as plain Markdown (a thematic break and text).
- Nesting is limited to 16 levels. Frontmatter comes before `:::define`.
- `importPostDocument` (`import_post_document` in Rust) reads `title`, `excerpt` and `tags` (a list or a comma-separated string) for editors that import a file; length limits are the host's.

## Directives

Most block extensions share one grammar:

```text
:::name key="value" other="value"
Any **Markdown**, including other directives.
:::
```

- Name: a letter, then letters or `-`; case-insensitive.
- Attributes: `key="value"` pairs separated by spaces. Values use double quotes; escape `\"` and `\\` inside. Values are HTML-escaped on output. Anything else on the line is ignored.
- The opening line may be indented up to three spaces, or prefixed by `>` inside a blockquote, or indented under a list item.
- A line with only `:::` closes the innermost open block. `:::embed` has no closing line.
- Blocks nest up to 16 levels; deeper opening lines are text.
- An unknown name, an unclosed block or a stray `:::` renders as plain text. A missing required attribute renders a red inline error such as `:::callout requires title="..."`.
- Directive lines inside code spans and fences are never parsed.

| Directive | Closing | Required attributes |
| --- | --- | --- |
| `:::note`, `:::tip`, `:::important`, `:::warning`, `:::caution` | `:::` | none |
| `:::callout` | `:::` | `title`; optional `icon` |
| `:::details` | `:::` | `summary` |
| `:::tabs`, `:::snippets` | `:::` | none; `:::snippets` takes optional `key` |
| `::tab` (inside tabs or snippets) | `::` | `label`; optional `icon` |
| `:::steps` | `:::` | none |
| `:::embed` | none | `url` |
| `:::math` | `:::` | none |
| `:::references` | `:::` | none, and no attributes allowed |
| `:::define` | `:::` | none |
| `:::if` / `:::elif` / `:::else` | `:::endif` | a condition after `if` and `elif` |
| `:::literal` | same number of colons | none |

## Callouts

Five alert types with a fixed title and icon:

```mdrs
:::note
Background the reader can skip.
:::

:::tip
A shortcut or best practice.
:::

:::important
A step that must not be skipped.
:::

:::warning
A breaking change or surprising behavior.
:::

:::caution
Risk of data loss, security exposure or irreversible damage.
:::
```

A custom callout takes a required `title` and an optional `icon`:

```mdrs
:::callout title="Changelog" icon="list"
**v2.1**: added variables and live data.
:::
```

`icon` (also on `::tab`) is a kebab-case [Lucide](https://lucide.dev/icons) name, falling back to Bootstrap Icons; force one set with `lucide-rocket` or `bi-github`. An unknown name shows no icon and no error.

## Details

```mdrs
:::details summary="What does server-side math mean?"
KaTeX renders the TeX on the server, so no client script is needed.
:::
```

- `summary` is required. Sections start collapsed and can hold any block, including nested details.

## Tabs and snippets

`:::tabs` holds prose; `:::snippets` holds code and adds copy and download controls for the active tab.

````mdrs
:::tabs
::tab label="Server-side rendering" icon="server"
The full HTML is built on the server.
::
::tab label="Client-side rendering" icon="monitor"
The page is built in the browser.
::
:::

:::snippets key="pm"
::tab label="bun"
```sh
bun add katex
```
::
::tab label="npm"
```sh
npm install katex
```
::
:::
````

- Every `::tab` needs `label` and closes with `::`. The first tab starts selected.
- `::tab` and `::` only count directly inside the group, at the same blockquote depth. Text before the first `::tab` is ignored.
- A group without tabs renders `:::tabs requires at least one ::tab`.
- All `:::snippets` groups on a page with the same `key` switch together.

## Steps

````mdrs
:::steps
1. Clone the repository.
2. Run `bun install`.
3. Start the dev server.
:::

:::steps
Text before the first heading stays above the timeline.

### Install dependencies

```sh
bun add katex
```

### Verify

Run the checks.
:::
````

- A list (bulleted or numbered) becomes numbered steps. Without a list, each `##`, `###` or `####` heading starts a step. If both exist, the list wins.

## Code blocks

````mdrs
```typescript filename="auth.ts" mark=2,5..7
import type { Session } from './types';
```
````

- The language comes first; options follow in any order.
- `filename="…"` labels the block and names the download; path segments and unsafe characters are stripped, length ≤ 100.
- `mark=` highlights lines: `3`, `1,4`, `2..5`, `1,3..4,8`. Out-of-range numbers and `0` are ignored.
- ` ```diff ` colors `+` and `-` lines.
- Shell languages (`sh`, `bash`, `zsh`, `fish`, `shell`, `nu`, `powershell`, `ps1`, `cmd`, `bat`, `terminal`, `console`) whose content is commands render as command blocks without line numbers; a shebang, control flow or a function definition keeps them a script.
- ` ```mermaid ` and ` ```chart ` render graphics (see Diagrams and charts).

## Task states

```mdrs
- [x] Done
- [*] In progress
- [/] Failed or cancelled
- [-] Skipped or on hold
- [!] Important
- [?] Question
- [ ] Open
```

- The marker comes first in the item, followed by a space. Works in bulleted and numbered lists and nests.

## Media and embeds

```mdrs
![Product demo](https://cdn.example.com/demo.webm "Product demo")

:::embed url="https://youtu.be/VyPwEZTIpVc"
:::embed url="https://codepen.io/user/pen/abcdef"
```

- An image source ending in `.mp4` or `.webm` renders a `<video>` with controls; the alt text becomes its label.
- `:::embed` is one line without a closing `:::`. YouTube (`watch?v=`, `shorts/`, `embed/`, `youtu.be/`) and CodePen pens embed in a 16:9 frame; other `http(s)` URLs become a plain link; a missing `url` is an error.

## Math

```mdrs
Euler's identity $$ e^{i\pi} + 1 = 0 $$ renders inline.

:::math
\int_{-\infty}^{\infty} e^{-x^2} \, dx = \sqrt{\pi}
:::
```

- Inline math is `$$…$$` on one line, tight against both delimiters or spaced on both sides; a mix such as `$$5 and $$` is text. The closing `$$` cannot be followed by a digit.
- A single `$` is always text. `\$$` is a literal `$$`.
- `:::math` is display math; it ends at the first `:::` line, so it cannot contain directives. It works inside list items and blockquotes.
- `${…}` interpolation works inside formulas. Invalid TeX renders KaTeX's red error span.

## Diagrams and charts

````mdrs
```mermaid
flowchart LR
  Visitor --> Scheme{Scheme}
  Scheme --> Site
  Scheme --> Code
```

```chart
type: line
title: Monthly active developers
x: month
y: users
data:
  - { month: "Jan", users: 1200 }
  - { month: "Feb", users: 1950 }
```
````

- Any Mermaid diagram type works; Mermaid runs with `securityLevel: 'strict'`. Colors follow the site theme.
- Chart fields: `type` (`line`, `bar`, `area`, `donut`, `pie`; default `line`), `title`, `subtitle`, `x` (default: first key of the first row), `y` (a field or a list of fields; default: second key), `series` (list of `{ key, label?, color? }`), `data` (rows), `height` (px, default 300).
- A spec starting with `{` is JSON, anything else YAML. Invalid specs render `Invalid chart specification: …`; no rows render `No chart data provided`.

## References

```mdrs
A statement with a source[^source].

## Further reading

:::references
[^source]: The [CommonMark spec](https://spec.commonmark.org).

:::
```

- Use at most one block, opened by exactly `:::references`. Leave a blank line before the closing `:::`.
- Without the block, footnotes go to a section at the end of the document.

## Variables

```mdrs
:::define
site_name: "example.com"
year: 2026
is_production: true
greeting: "Welcome to " + this.site_name
locales: ["en", "id"]
stats: { directives: 14, stable: true }
price: 120000, discount: 0.15 // comma-separated entries and comments
final_price: this.price * (1 - this.discount)
:::

**${greeting}.** © ${year}. First locale: ${locales[0]} of ${locales.length}.
```

- `:::define` is the first block of the body (frontmatter may precede it), appears once and holds at least one entry. Otherwise `${…}` stays plain text.
- Entries are `name: expression`, separated by new lines or commas, evaluated top to bottom. Inside the block, earlier entries are `this.name`; a bare name is an error. Names are identifiers and cannot be reserved words, `this`, `get`, `elif`, `endif`, `null`, `undefined`, `NaN` or `Infinity`. Duplicates keep the first value.
- Values: strings, numbers (no exponent form), booleans, arrays and objects with bare keys.
- Single-quoted strings are literal (escapes `\'`, `\\`). Double-quoted strings expand `$name` and `${expr}` (escapes `\"`, `\\`, `\n`, `\t`, `\$`). A `$` not followed by a letter, `_` or `{` is literal.
- Operators, lowest precedence first: `? :`, `||`, `&&`, `==` `!=` (deep, type-strict), `>` `<` `>=` `<=` (numbers), `+` (numbers, or concatenation when either side is a string), `-`, `*` `/` `%`, unary `!` and `-`. Paths: `obj.key`, `obj["key"]`, `list[0]`, `list.length`. No function calls besides `get()`, no implicit conversion.
- In the body, `${expr}` inserts the display value (arrays and objects as JSON); the result is parsed as Markdown. Interpolation applies in text, headings, lists, tables, link text, directive bodies, attribute values and math, never in code.
- Errors render a red `[define error]` marker with the message, for example `'x' is undefined` or `'+' requires two numbers or at least one string`.

## Conditionals

```mdrs
:::define
stable: false
version: "2.1"
count: 3
:::

This is ${if stable}the **stable** release${else}preview build ${version}${endif}.

:::if count > 0
There are ${count} items.
:::elif count == 0
Nothing yet.
:::else
Unknown.
:::endif
```

- Conditions must evaluate to a boolean.
- Inline `${if}…${elif}…${else}…${endif}` works inside one paragraph, nests 8 levels and needs a `:::define` block.
- Block `:::if`, `:::elif`, `:::else`, `:::endif` stand on their own lines (indent ≤ 3), nest 16 levels and work without `:::define` (for example with `get()`).
- For short values prefer the ternary: `${stable ? "stable" : "preview"}`.

## Live data

```mdrs
:::define
author: get('https://api.example.com/v1/author', '.profile.name')
:::

Written by **${author}**.
```

- `get(url, path)` reads one value from a public JSON API during rendering and works in any expression.
- `url`: `https://`, no credentials, public host (no localhost, private or link-local ranges, no IP literals). The response must be 2xx, JSON, ≤ 256 KB, within 5 seconds; redirects are not followed; no cookies are sent.
- `path`: jq-style, starting with `.`: `.name`, `.profile.name`, `.items[0].title`, `.["odd-key"]`.
- The value must be a string, number or boolean. Each URL is fetched once per render; at most 10 distinct URLs per document.
- In `@mdrs/core` 0.1.0-alpha.10 and the `mdrs` crate, `get()` is answered by the caller's fetcher or a map of responses; the renderer never fetches on its own.

## Escaping

| To show literally | Use |
| --- | --- |
| Markdown punctuation | a backslash: `\*` |
| `$$` | `\$$` |
| `${name}`, `${if x}` | nothing without `:::define`; otherwise `\${name}`, a code span or fence, or `:::literal` |
| A directive | a code span or fence, or `:::literal` |
| A fence inside an example | a longer outer fence (four backticks around three) |

```mdrs
::::literal
:::note
A callout shown as source.
:::
::::
```

`:::literal` outputs its body as escaped preformatted text and ends at the first line with the same number of colons as its opening, so open with four colons to show a complete directive.
