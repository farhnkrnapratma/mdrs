# Limits

The renderer bounds every kind of work a document can cause.

| Limit | Value | When it is hit |
| --- | --- | --- |
| Document size | 500,000 UTF-16 code units (`MAX_DOCUMENT_LENGTH`) | Rendering throws `Markdown document is too large (actual > maximum).` |
| Rendered output | 2,000,000 UTF-16 code units, for expanded definitions and for the HTML | Rendering throws the same error |
| Directive nesting | 16 levels | Deeper opening lines are plain text |
| `:::if` nesting | 16 levels | Deeper `:::if` lines are plain text |
| `${if}` nesting | 8 levels | A `[define error]` marker |
| Expression nesting | 64 levels of brackets, `get()` arguments, unary operators, chained operators and template expansions | A `[define error]` marker: `Expressions nest at most 64 levels deep` |
| `${…}` expression length | 2,000 characters | The `${…}` stays as plain text |
| `get()` URLs | 10 different URLs per document | Further calls fail with a `[define error]` marker |
| Frontmatter nesting | 16 levels | The frontmatter is invalid and ignored |

UTF-16 code units are what a JavaScript string's `length` counts. Most characters count as one; emoji and other characters outside the Basic Multilingual Plane count as two.

Rich documents grow when rendered: icons, math and diagrams add markup, so the HTML of a feature-heavy document is often four to five times the size of its source. Such a document can reach the output limit at around 400,000 characters, before the input limit.

The size limits are the only ones that stop a render. Every other limit turns the offending part into plain text or a marker, and the rest of the document renders normally. The language server reports the same nesting limits as diagnostics.

## Time

Rendering time grows in proportion to the document's size. The test suite checks this for the constructs that once grew faster, such as many unclosed `:::literal` blocks. A 500,000-character document of plain prose renders in a few hundred milliseconds on a desktop machine.

## Live data

The renderer does not limit how long your fetcher takes or how much it returns. Set those limits in the fetcher ([Live data](../02-guides/02-live-data.md#a-safe-fetcher-on-a-server)).

## See also

- [Security](../06-explanation/01-security.md)
- [Troubleshooting](07-troubleshooting.md)

---

[← Command line](05-command-line.md) · [Documentation index](../README.md) · [Troubleshooting →](07-troubleshooting.md)
