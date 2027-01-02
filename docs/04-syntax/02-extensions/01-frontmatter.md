# Frontmatter

A document can start with a block of YAML metadata, the same convention as MDX, Jekyll, Hugo and GitHub. MDRS treats it like a comment: it never shows up in the rendered page or in the `.txt` output.

```mdrs
---
title: Shipping MDRS
excerpt: What changed when the Markdown engine became a drop-in superset.
tags: [mdrs, markdown]
---

# Shipping MDRS

The body starts here.
```

Renders only the heading and the paragraph.

## Rules

- **Only at the very top.** The opening `---` must be the first line of the file. An optional byte-order mark is allowed, but no blank line before it.
- **Only one.** The block closes at the next line that is `---` (or `...`). Any later `---` line is an ordinary thematic break, as in plain Markdown.
- **YAML mapping.** The content has to parse as YAML and be a mapping of keys to values. Nesting is limited to 16 levels.
- **Drop-in fallback.** If the YAML doesn't parse, or isn't a mapping, the document renders exactly as plain Markdown would (a thematic break followed by text), and save validation reports `Frontmatter is not valid YAML: …` or `Frontmatter must be a YAML mapping of keys to values.`
- **Before `:::define`.** When both are present, the order is frontmatter, then the [`:::define`](13-variables.md) block, then the body.

```mdrs
---
title: Live values
tags: [mdrs]
---
:::define
city: get('https://api.my-site.example/v1/author', '.profile.city')
:::

Written in ${city}.
```

## Importing a document

MDRS itself accepts any keys. `import_post_document` (`importPostDocument` in JavaScript) reads the three keys a typical editor or CMS fills in from an imported `.md` or `.mdrs` file:

| Key | Result | Notes |
| --- | --- | --- |
| `title` | `title` | A string, trimmed. |
| `excerpt` | `excerpt` | A string, trimmed. |
| `tags` | `tags` | A list (`[a, b]`) or a comma-separated string. |

It also returns the body without the frontmatter and leading blank lines, the names of the other keys in `ignored`, and `error` when the frontmatter can't be used. Length limits and required fields are the host's to enforce.

[`SHOWCASE.md`](../SHOWCASE.md) is a complete example that imports cleanly.

Source: `src/frontmatter.rs` (`extract_frontmatter`, `import_post_document`), `src/lib.rs` (`render_markdown_unsafe`).

---

[← Raw HTML](../01-markdown/08-raw-html.md) · [Syntax reference](../README.md) · [Documentation index](../../README.md) · [Directives →](02-directives.md)
