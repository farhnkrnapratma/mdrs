---
name: mdrs
description: Write, edit and review MDRS (Markdown Rich Syntax, `.mdrs` files), the Markdown superset with `:::` directives (callouts, details, tabs, snippets, steps, embeds), extended task states, KaTeX math, Mermaid diagrams, charts, references, `:::define` variables, `${…}` interpolation, conditionals and `get()` live data. Use when a file ends in `.mdrs`, when content is rendered with `@mdrs/core`, `@mdrs/dom` or an Idstead site, or when the user asks for MDRS syntax.
---

# MDRS

MDRS is CommonMark plus GitHub Flavored Markdown with extra syntax. Plain Markdown renders exactly as in any GFM renderer; the extras only apply where plain Markdown has no meaning, or where the document opts in (interpolation needs a `:::define` block). Write standard Markdown first and reach for MDRS syntax only where it adds something.

The full syntax is in [references/syntax.md](references/syntax.md). Read the section you need before using a construct you have not used in this conversation.

## Document shape

```mdrs
---
title: Shipping MDRS
tags: [mdrs, markdown]
---

:::define
project: "MDRS"
stable: false
:::

# Hello from ${project}

Plain **Markdown**, [links](https://commonmark.org) and `code` work as usual.

:::tip
Directives open with `:::name` and close with a bare `:::`.
:::
```

Order is fixed: optional YAML frontmatter on line 1, then the optional `:::define` block, then the body.

## Quick reference

| Need | Write |
| --- | --- |
| Callout | `:::note`, `:::tip`, `:::important`, `:::warning`, `:::caution` … `:::` |
| Titled callout | `:::callout title="Changelog" icon="rocket"` … `:::` |
| Collapsible section | `:::details summary="Why?"` … `:::` |
| Prose tabs | `:::tabs`, then `::tab label="A" icon="server"` … `::` per tab, then `:::` |
| Code tabs, synced by key | `:::snippets key="pm"` with `::tab label="bun"` … `::` sections |
| Numbered timeline | `:::steps` around a list, or around `###` headings |
| YouTube or CodePen | `:::embed url="https://youtu.be/ID"` (one line, no closing `:::`) |
| Task states | `- [x]` done, `[*]` in progress, `[/]` failed, `[-]` skipped, `[!]` important, `[?]` question, `[ ]` open |
| Inline math | `$$ e^{i\pi} + 1 = 0 $$` (double dollars, one line) |
| Display math | `:::math` … `:::` |
| Code block options | ` ```ts filename="auth.ts" mark=2,5..7 ` |
| Diagram | ` ```mermaid ` fence |
| Chart | ` ```chart ` fence with a YAML or JSON spec (`type`, `x`, `y`, `data`) |
| Visible bibliography | footnote definitions inside one `:::references` … `:::` block |
| Variables | `:::define` block first, then `${name}` or `${expr}` in the body |
| Conditional text | `${if cond}…${elif cond}…${else}…${endif}` |
| Conditional blocks | `:::if cond` … `:::elif cond` … `:::else` … `:::endif` |
| Live value | `get('https://api.example.com/v1/x', '.path.to.value')` in an expression |
| Show syntax literally | code span, code fence, `\${name}`, or `:::verbatim` / `::::verbatim` |

## Rules that are easy to get wrong

- **Directives** need the bare `:::` closing line; an unclosed or unknown directive renders as plain text. Attribute values always use double quotes, `key="value"`, separated by spaces, with no braces or commas. Names are case-insensitive. Blocks nest up to 16 levels; each `:::` closes the innermost open block.
- **Required attributes:** `:::callout` needs `title`, `:::details` needs `summary`, every `::tab` needs `label`, `:::embed` needs `url`.
- **Tabs:** `::tab` and `::` only count directly inside `:::tabs` or `:::snippets`; text before the first `::tab` is dropped.
- **Math:** a single `$` is never math, so prices are safe. Inline math is `$$…$$` on one line, either tight (`$$x^2$$`) or spaced on both sides (`$$ x^2 $$`). `:::math` cannot contain other directives.
- **Variables:** `:::define` must be the first block of the body (after frontmatter) and hold at least one entry. Without it, `${…}` and `${if}` are plain text. Inside the block, earlier entries are referenced as `this.name`; in the body, by bare name. Single-quoted strings are literal, double-quoted strings expand `$name` and `${expr}`. There are no function calls besides `get()`, and no implicit conversion: `"1" == 1` is `false` and `true + 1` is an error.
- **Conditions** must be booleans: write `:::if count > 0`, not `:::if count`.
- **`get(url, path)`** takes an `https://` URL to a public JSON endpoint and a jq-style path starting with `.`; the value must be a string, number or boolean. At most 10 distinct URLs per document.
- **References:** at most one `:::references` block, opened by exactly `:::references`, with a blank line before its closing `:::`.
- **Code is never interpreted:** directives, math and interpolation inside code spans and fences stay literal. To show a fence that contains a fence, make the outer fence longer.
- Every generated class and ID starts with `mdrs`; never invent other class names in raw HTML and expect styling.

## Engine support

The syntax above is what the MDRS syntax guide and the TypeScript engine (in Idstead, with `@mdrs/dom` in the browser) implement. The Rust renderer published as `@mdrs/core` 1.0.0-alpha4 and the `mdrs` crate is a port that does not support everything yet. When the target is `@mdrs/core` or the crate, avoid these or check the output:

| Construct | `@mdrs/core` 1.0.0-alpha4 |
| --- | --- |
| GitHub alerts (`> [!NOTE]`) | plain blockquote: use `:::note` |
| `get()` live data | not available |
| Expressions in `${…}` (`${n + 1}`, `${a ? b : c}`, paths like `${list[0]}`) | left as text: only `${name}` is replaced |
| String expansion (`"Hi $name"`) and `this.` references in `:::define` | not evaluated |
| Undefined variables | the render throws instead of showing a `[define error]` marker |
| `:::math` display blocks | source text, not typeset (inline `$$…$$` is typeset) |
| `:::embed` | empty container |
| `.mp4`/`.webm` image syntax | `<img>`, not `<video>` |
| Code fence `filename="…"` and `mark=…` | dropped |
| `:::details` | unstyled `<details>` without `mdrs-` classes |
| Charts | placeholder for a browser script, as in the TypeScript engine |
| Mermaid | drawn to inline SVG by pelers; a diagram it cannot draw stays a placeholder |

## Check your work

When the `mdrs` MCP server is available (`bunx @mdrs/mcp`), call its `check` tool on every document you write and fix each reported problem; use `render` to see the HTML `@mdrs/core` produces, `syntax` for a reference section and `directive` for one directive's attributes. Without it, re-read the rules above and the matching section of [references/syntax.md](references/syntax.md).
