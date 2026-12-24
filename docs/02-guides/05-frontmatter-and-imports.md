# Frontmatter and imports

A document can start with YAML frontmatter. The renderer leaves it out of the page; these functions give it to you. The rules for writing frontmatter are in [Frontmatter](../04-syntax/02-extensions/01-frontmatter.md).

## Read the frontmatter

```ts
import { extractFrontmatter } from "@mdrs/core";

const { data, body, error } = extractFrontmatter(`---
title: Shipping MDRS
draft: true
---
# Shipping MDRS`);

data;  // { title: "Shipping MDRS", draft: true }
body;  // "# Shipping MDRS"
error; // undefined
```

The YAML is parsed with the YAML 1.2 core schema, so `yes` and `no` stay strings and only `true` and `false` are booleans. When the block is not valid YAML, or is not a mapping, `data` is `null`, `body` is the whole document (it then renders as plain Markdown would), and `error` says why:

```ts
extractFrontmatter("---\ntitle: [unclosed\n---\nBody").error;
// "Frontmatter is not valid YAML: while parsing a flow sequence, expected ',' or ']' (2:1)"
```

## Import a post

`importPostDocument` reads the three fields a blog or CMS usually fills in from an uploaded `.md` or `.mdrs` file:

```ts
import { importPostDocument } from "@mdrs/core";

importPostDocument(`---
title: "  Hello  "
excerpt: A short summary.
tags: mdrs, markdown
author: Ada
---

# Hello`);
// {
//   title: "Hello",
//   excerpt: "A short summary.",
//   tags: ["mdrs", "markdown"],
//   body: "# Hello",
//   ignored: ["author"]
// }
```

- `title` and `excerpt` are trimmed strings; other types are left out.
- `tags` is a YAML list or a comma-separated string.
- `body` has the frontmatter and the blank lines after it removed.
- `ignored` names the other keys, so you can tell the user what was not imported.
- `error` is set when the frontmatter is invalid.

Required fields and length limits are yours to check.

## Plain text for excerpts and search

`markdownToPlainText` turns a document into readable text: markup is removed, directives keep their content, math keeps its source, and entities are decoded. Use it for search indexes, meta descriptions and reading-time estimates:

```ts
import { markdownToPlainText } from "@mdrs/core";

markdownToPlainText("# Title\n\nSome **bold** text with a [link](https://example.com).");
// "Title\n\nSome bold text with a link."
```

`decodeHtmlEntities(text)` decodes the handful of entities that page text and titles use: `&amp;`, `&lt;`, `&gt;`, `&quot;`, `&apos;`, `/` written as `&#x2F;`, and their numeric forms. `&nbsp;` becomes a plain space, and `&ndash;` and `&mdash;` become `-`. Other entities, such as `&copy;`, stay as they are.

## Recognising MDRS files

`isMdrsPath(path)` is `true` when a path ends in `.mdrs`, in any letter case, and `FILE_EXTENSION` is `"mdrs"`.
