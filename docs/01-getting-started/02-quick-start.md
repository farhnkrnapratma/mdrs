# Quick start

In this tutorial you render a first MDRS document, then a page with a table of contents, in Node.js or Bun, in a browser and in Rust. Each step shows the exact output, so you can compare it with yours.

## Prerequisites

- `@mdrs/mdrs` installed in a project folder, or `mdrs` added to a Rust project ([Installation](01-installation.md)).

## 1. Render a document

Create `render.mjs`:

```js
import { renderMarkdown } from "@mdrs/mdrs";

const html = renderMarkdown(`# Hello

A **rich** document.

:::note
Callouts, tabs, steps, math and diagrams work out of the box.
:::`);

console.log(html);
```

Run it with `node render.mjs` or `bun render.mjs`. Output:

```html
<h1>Hello</h1>
<p>A <strong>rich</strong> document.</p>
<div class="mdrs-alert mdrs-alert--note">
  <div class="mdrs-alert-title">
    <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="mdrs-icon mdrs-icon-info"><circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><path d="M12 8h.01"/></svg>
    <span>Note</span>
  </div>
  <div class="mdrs-alert-content">
<p>Callouts, tabs, steps, math and diagrams work out of the box.</p>
</div>
</div>
```

`renderMarkdown` returns sanitized HTML as a string. It runs synchronously and throws an `Error` only when the document is too large (more than 500,000 characters), its HTML would be too large (more than 2,000,000 characters), or it breaks a structural rule, such as having two `:::references` blocks. Mistakes inside a document, such as an unknown variable, render as visible markers instead of throwing.

## 2. Render a page with a table of contents

Most sites want heading ids and a list of headings as well. Create `page.mjs`:

```js
import { prepareMarkdownPage } from "@mdrs/mdrs";

const page = prepareMarkdownPage("## Install\n\nRun it.\n\n## Use\n\nSee [install](#install).", {
  internalOrigins: ["https://example.com"],
});

console.log(page.html);
console.log(page.headings);
```

Run `node page.mjs`. Output:

```text
<h2 id="mdrs-install">Install</h2>
<p>Run it.</p>
<h2 id="mdrs-use">Use</h2>
<p>See <a href="#mdrs-install">install</a>.</p>

[
  { id: 'mdrs-install', text: 'Install', level: 2 },
  { id: 'mdrs-use', text: 'Use', level: 2 }
]
```

Every heading has an id that starts with `mdrs-`, and the link to `#install` was rewritten to match. [Rendering pages](../02-guides/01-rendering-pages.md) explains the headings, the link handling and the styling hooks.

## 3. Render in a browser

With a bundler such as Vite, the same import works: the `browser` export condition loads the WebAssembly build before your code runs.

```ts
import { renderMarkdown } from "@mdrs/mdrs";

document.querySelector("#preview")!.innerHTML = renderMarkdown("# Hello");
```

The element with the id `preview` shows a "Hello" heading. To download the module only when it is needed, use `@mdrs/mdrs/lazy` and call `load()` first ([Browsers and WebAssembly](../02-guides/03-browsers-and-webassembly.md)).

## 4. Render in Rust

Put this in `src/main.rs` of a project that depends on `mdrs`:

```rust
use mdrs::{RenderOptions, prepare_markdown_page, render_markdown};

fn main() -> Result<(), mdrs::RenderError> {
    let html = render_markdown("# Hello\n\nA **rich** document.")?;
    let page = prepare_markdown_page("## Install", &RenderOptions::default())?;
    println!("{html}");
    println!("{}", page.headings[0].id);
    Ok(())
}
```

Run `cargo run`. Output:

```text
<h1>Hello</h1>
<p>A <strong>rich</strong> document.</p>

mdrs-install
```

## 5. Style the output

Every class and id the renderer generates starts with `mdrs`, and the HTML carries no styling of its own. Wrap it in an element with the `mdrs` class and load a stylesheet: `mdrs.css` from `@docvelte/dom` gives the default look, or write your own against the class contract in [Styling](../04-syntax/03-reference/03-styling.md).

## Troubleshooting

| Problem | Fix |
| --- | --- |
| `SyntaxError: Cannot use import statement outside a module` | Name the file `.mjs`, or add `"type": "module"` to `package.json` |
| The HTML has no styling | Wrap it in `<div class="mdrs">` and load `mdrs.css` from `@docvelte/dom` |
| Math shows as broken text | Load the KaTeX stylesheet and fonts on the page |
| `load()` fails in Node.js | Use the native `@mdrs/mdrs` in Node.js; `@mdrs/mdrs/lazy` is for browsers |

More problems and fixes are in [Troubleshooting](../05-reference/07-troubleshooting.md).

## Next steps

- [Guides](../02-guides/README.md): live data, browsers, storing rendered HTML, Rust.
- [Syntax reference](../04-syntax/README.md): everything a document can contain.
- [Language server](../03-language-server.md): editor support for `.mdrs` files.

---

[← Installation](01-installation.md) · [Documentation index](../README.md) · [Guides →](../02-guides/README.md)
