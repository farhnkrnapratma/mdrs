# Installation

This page installs the MDRS renderer for JavaScript or Rust and checks that it works. It takes about two minutes.

## Prerequisites

- For JavaScript: Node.js 20 or newer, or Bun 1.5 or newer, and a project folder with a `package.json`.
- For Rust: Rust 1.85 or newer (the crate uses the 2024 edition).

## JavaScript and TypeScript

```sh
npm install @mdrs/mdrs      # or: bun add @mdrs/mdrs, pnpm add @mdrs/mdrs
```

`@mdrs/mdrs` runs the Rust renderer in two forms:

- **Node.js and Bun** load a prebuilt native addon. It comes as an optional dependency for your platform, so nothing is compiled on install.
- **Browsers** load a WebAssembly build. Bundlers pick it through the package's `browser` export condition; see [Browsers and WebAssembly](../02-guides/03-browsers-and-webassembly.md).

The package ships its own TypeScript types.

### Supported platforms

| OS | Architectures |
| --- | --- |
| Linux (glibc) | x64, arm64 |
| macOS | arm64, x64 |
| Windows | x64, arm64 |

Anywhere else, such as Alpine Linux (musl) or 32-bit ARM, there is no native addon and `@mdrs/mdrs` does not switch to WebAssembly by itself: use the WebAssembly build through `@mdrs/mdrs/lazy`.

## Rust

```sh
cargo add mdrs
```

The crate needs no features for rendering. The optional `language` feature adds the editor analysis behind the language server ([Rust API](../05-reference/02-rust-api.md)).

## Check the installation

Run one render from the project folder:

```sh
node --input-type=module -e 'import { renderMarkdown } from "@mdrs/mdrs"; console.log(renderMarkdown("**ok**"))'
```

Output:

```html
<p><strong>ok</strong></p>
```

If you see a paragraph with a `<strong>` element, the native addon loaded and the renderer works.

## Pre-release versions

MDRS is a pre-release: every published version has a suffix such as `-alpha.1`. `cargo add mdrs` and `npm install @mdrs/mdrs` still pick the newest one. `cargo install` does not: it only installs a pre-release when you name the version, so the language server installs with `cargo install mdrs --features lsp --version <version>`, where `<version>` is the latest one on [crates.io](https://crates.io/crates/mdrs).

Pin an exact version while MDRS is a pre-release. A new pre-release may change syntax or output; the [changelog](https://github.com/farhnkrnapratma/mdrs/blob/main/CHANGELOG.md) lists each change, and breaking ones are marked.

## Other packages

| Package | What it is |
| --- | --- |
| `@mdrs/lsp`, crate `mdrs` with the `lsp` feature | The language server ([Language server](../03-language-server.md)) |
| `@mdrs/mcp` | A Model Context Protocol server that lets an AI assistant check and render MDRS ([AI assistants](../02-guides/07-ai-assistants.md)) |
| `@docvelte/dom`, `@docvelte/editor` | Browser enhancers (copy buttons, tabs, charts) and the default stylesheet, from [docvelte](https://github.com/farhnkrnapratma/docvelte) |

## Troubleshooting

| Problem | Fix |
| --- | --- |
| Importing `@mdrs/mdrs` fails with a missing native module | The addon for your platform is an optional dependency. Reinstall without `--omit=optional` (or `--no-optional`), or delete the lockfile entry made on another platform and install again. On a platform with no prebuilt addon, use `@mdrs/mdrs/lazy` |
| `cargo install mdrs --features lsp` cannot find the crate | `cargo install` skips pre-releases unless you name one: add `--version <version>` |
| `mdrs-language-server` from `@mdrs/lsp` says its binary is not installed | Reinstall `@mdrs/lsp` without `--omit=optional`, or install the server with Cargo |

More problems and fixes are in [Troubleshooting](../05-reference/07-troubleshooting.md).

## Next steps

- [Quick start](02-quick-start.md): render a first document in Node.js, a browser and Rust.
- [Language server](../03-language-server.md): editor support for `.mdrs` files.

---

[Getting started](README.md) · [Documentation index](../README.md) · [Quick start →](02-quick-start.md)
