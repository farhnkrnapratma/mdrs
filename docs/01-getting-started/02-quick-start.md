# Quick start

## Node.js and Bun

```ts
import { renderMarkdown } from "@mdrs/core";

const html = renderMarkdown(`# Hello

A **rich** document.

:::note
Callouts, tabs, steps, math and diagrams work out of the box.
:::`);
```

`renderMarkdown` returns sanitized HTML as a string. It runs synchronously and throws an `Error` only when the document is too large (more than 500,000 characters) or breaks a structural rule such as having two `:::references` blocks. Mistakes inside a document, such as an unknown variable, render as visible markers instead of throwing.

## A page with a table of contents

Most sites want heading ids and a list of headings as well:

```ts
import { prepareMarkdownPage } from "@mdrs/core";

const page = prepareMarkdownPage(source, {
  internalOrigins: ["https://example.com"],
});

page.html;     // HTML with id="mdrs-…" on every heading
page.headings; // [{ id: "mdrs-install", text: "Install", level: 2 }, …]
```

[Rendering pages](../02-guides/01-rendering-pages.md) explains the headings, the link handling and the styling hooks.

## In a browser

With a bundler such as Vite, the same import works: the `browser` export condition loads the WebAssembly build before your code runs.

```ts
import { renderMarkdown } from "@mdrs/core";

document.querySelector("#preview")!.innerHTML = renderMarkdown("# Hello");
```

To download the module only when it is needed, use `@mdrs/core/lazy` and call `load()` first ([Browsers and WebAssembly](../02-guides/03-browsers-and-webassembly.md)).

## Rust

```rust
use mdrs::{RenderOptions, prepare_markdown_page, render_markdown};

fn main() -> Result<(), mdrs::RenderError> {
    let html = render_markdown("# Hello\n\nA **rich** document.")?;
    let page = prepare_markdown_page("## Install", &RenderOptions::default())?;
    assert_eq!(page.headings[0].id, "mdrs-install");
    println!("{html}");
    Ok(())
}
```

## What the output looks like

Every class and id the renderer generates starts with `mdrs`:

```html
<div class="mdrs-alert mdrs-alert--note">
  <div class="mdrs-alert-title">…<span>Note</span></div>
  <div class="mdrs-alert-content"><p>…</p></div>
</div>
```

The HTML carries no styling of its own. Wrap it in an element with the `mdrs` class and load a stylesheet: `mdrs.css` from `@mdrs/dom` gives the default look, or write your own against the class contract in [Styling](../04-syntax/03-reference/03-styling.md).

## Next steps

- [Guides](../02-guides/README.md): live data, browsers, storing rendered HTML, Rust.
- [Syntax reference](../04-syntax/README.md): everything a document can contain.
- [Language server](../03-language-server.md): editor support for `.mdrs` files.
