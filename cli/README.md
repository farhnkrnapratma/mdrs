# @mdrs/lsp

The language server for [MDRS](https://github.com/farhnkrnapratma/mdrs) (Markdown Rich Syntax). It installs `mdrs-language-server`, the language server editors run for `.mdrs` files: diagnostics, completions, hovers, document symbols, folding, and the definitions and references of `:::define` variables.

```sh
npm install --global @mdrs/lsp
# or
bun add --global @mdrs/lsp

mdrs-language-server --version
```

The command is a small launcher for the native binary in `@mdrs/lsp-<platform>-<arch>`, which npm and bun install as an optional dependency for Linux, macOS and Windows on x64 and arm64. On other systems, build it with `cargo install mdrs --features lsp --version <version>`, using the latest version on [crates.io](https://crates.io/crates/mdrs).

Editor setup is described in [docs/03-language-server.md](https://github.com/farhnkrnapratma/mdrs/blob/main/docs/03-language-server.md).

Licensed under either of MIT or Apache-2.0, at your option.
