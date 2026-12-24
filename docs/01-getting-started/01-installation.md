# Installation

## JavaScript and TypeScript

```sh
npm install @mdrs/core      # or: bun add @mdrs/core, pnpm add @mdrs/core
```

`@mdrs/core` runs the Rust renderer in two forms:

- **Node.js and Bun** load a prebuilt native addon. It comes as an optional dependency for your platform, so nothing is compiled on install.
- **Browsers** load a WebAssembly build. Bundlers pick it through the package's `browser` export condition; see [Browsers and WebAssembly](../02-guides/03-browsers-and-webassembly.md).

The package ships its own TypeScript types.

### Supported platforms

| OS | Architectures |
| --- | --- |
| Linux | x64 and arm64 (glibc and musl), armv7, ppc64le, s390x, riscv64 |
| macOS | arm64, x64 |
| Windows | x64, arm64, ia32 |

Anywhere else, use the WebAssembly build through `@mdrs/core/lazy`.

## Rust

```sh
cargo add mdrs
```

The crate needs no features for rendering. The optional `language` feature adds the editor analysis behind the language server ([Rust API](../05-reference/02-rust-api.md)).

## Pre-release versions

MDRS is a pre-release: every published version has a suffix such as `-alpha.9`. `cargo add mdrs` and `npm install @mdrs/core` still pick the newest one. `cargo install` does not: it only installs a pre-release when you name the version, so the language server installs with `cargo install mdrs-language-server --version <version>`, where `<version>` is the latest one on [crates.io](https://crates.io/crates/mdrs-language-server).

Pin an exact version while MDRS is a pre-release. A new pre-release may change syntax or output; the [changelog](https://github.com/farhnkrnapratma/mdrs/blob/main/CHANGELOG.md) lists each change, and breaking ones are marked.

## Other packages

| Package | What it is |
| --- | --- |
| `@mdrs/cli`, crate `mdrs-language-server` | The language server ([Language server](../03-language-server.md)) |
| `@mdrs/mcp` | A Model Context Protocol server that lets an AI assistant check and render MDRS ([AI assistants](../02-guides/07-ai-assistants.md)) |
| `@mdrs/dom`, `@mdrs/editor` | Browser enhancers (copy buttons, tabs, charts) and the default stylesheet, from [docs-kit](https://github.com/farhnkrnapratma/docs-kit) |
