# Blockquotes and tables

## Blockquotes

Prefix each line with `>`. Blockquotes can hold any other block, including lists, code and nested quotes.

```mdrs
> A greater-than sign opens a blockquote.
>
> > Nested quote.
>
> - A list inside the quote
```

```html
<blockquote>
    <p>A greater-than sign opens a blockquote.</p>
    <blockquote>
        <p>Nested quote.</p>
    </blockquote>
    <ul class="mdrs-list mdrs-list--unordered">
        …
    </ul>
</blockquote>
```

Directives work inside quotes too. Prefix their lines with `>` like any other content:

```mdrs
> :::note
> Callouts render inside the quote.
> :::
```

## Tables

Tables need a header row and a delimiter row. Colons in the delimiter row set the column alignment.

```mdrs
| Feature | Engine | Output |
| :--- | :---: | ---: |
| Math | KaTeX | HTML + MathML |
| Diagrams | Mermaid | SVG |
| Charts | LayerChart | SVG |
```

```html
<div class="mdrs-table">
    <table>
        <thead>
            <tr>
                <th align="left">Feature</th>
                <th align="center">Engine</th>
                <th align="right">Output</th>
            </tr>
        </thead>
        <tbody>
            …
        </tbody>
    </table>
</div>
```

- `:---` aligns left, `:---:` centres and `---:` aligns right; plain `---` uses the default.
- Cells hold inline Markdown only: emphasis, code, links, math. Write a literal `|` inside a cell as `\|`.
- The outer pipes are optional, and the columns don't have to line up in the source.
- Every table is wrapped in a horizontally scrollable `div.mdrs-table`, so wide tables don't break the layout on phones.

Source: `src/blocks.rs` (tables), `src/containers.rs` (directives inside quotes).

---

[← Lists](04-lists.md) · [Syntax reference](../README.md) · [Documentation index](../../README.md) · [Code →](06-code.md)
