# Render options

Every rendering function takes an optional options object (JavaScript) or a `&RenderOptions` (Rust).

| JavaScript | Rust | Type | Default | Description | Example |
| --- | --- | --- | --- | --- | --- |
| `internalOrigins` | `internal_origins` | `readonly string[]` / `Vec<String>` | none | Origins whose absolute links open in the same tab | `["https://example.com"]` |
| `diagrams` | `diagrams` | `"pelers" \| "placeholder"` / `Diagrams` | `"pelers"` / `Diagrams::Pelers` | Draw Mermaid diagrams as SVG, or leave a placeholder for the browser | `"placeholder"` |

## `internalOrigins`

Origins whose absolute links count as internal. A link is internal when its origin (`scheme://host:port`) equals the origin of an entry; the entry's path is ignored, so `https://example.com/docs` matches any link on `https://example.com`.

| Link | Result |
| --- | --- |
| Internal, relative (`/about`) or in-page (`#usage`) | Left as it is |
| Any other absolute link | `target="_blank"`, `rel="noopener noreferrer"`, class `mdrs-external-link` and an arrow icon |

## `diagrams`

How ```` ```mermaid ```` blocks are emitted.

| Value | Output |
| --- | --- |
| `"pelers"` | Inline SVG drawn by [pelers](https://github.com/farhnkrnapratma/pelers). A diagram pelers cannot draw falls back to a placeholder |
| `"placeholder"` | A placeholder element that carries the diagram source, for a browser-side renderer such as Mermaid |

Charts are always placeholders, whatever this option says; `@docvelte/dom` draws them in the browser.

Changing an option changes the output, so stored renders made with other options must be rendered again ([Storing rendered HTML](../02-guides/04-storing-rendered-html.md)).

## See also

- [Output](04-output.md)
- [Storing rendered HTML](../02-guides/04-storing-rendered-html.md)

---

[← Rust API](02-rust-api.md) · [Documentation index](../README.md) · [Output →](04-output.md)
