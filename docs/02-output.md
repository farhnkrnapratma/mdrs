# Output

The HTML is sanitized: raw HTML is reduced to a safe subset, event handlers are stripped and unsafe URLs are removed. Generated classes start with `mdrs-`. Math is typeset to KaTeX HTML. Mermaid diagrams are drawn to inline SVG by [pelers](https://github.com/farhnkrnapratma/pelers), themeable through its `--pelers-*` CSS variables; a diagram pelers cannot draw, and every diagram when `diagrams` is `"placeholder"`, is emitted as a placeholder that carries its source. Charts are always placeholders for a browser-side script.

## Limitations

The Rust renderer is a port of the TypeScript engine described in the syntax guide and does not match it byte for byte yet. Known gaps:

- GitHub alert blockquotes (`> [!NOTE]`) render as plain blockquotes; use `:::note` and the other callout directives.
- Live data (`get(url, path)`) and other asynchronous resolvers are not available, because the bindings are synchronous.
