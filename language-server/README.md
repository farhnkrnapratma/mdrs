# mdrs-language-server

The language server for [MDRS](https://github.com/farhnkrnapratma/mdrs) (Markdown Rich Syntax) documents. It reports diagnostics, offers completions, hovers, document symbols and folding ranges, and jumps to the definitions, references and highlights of `:::define` variables.

```sh
cargo install mdrs-language-server
mdrs-language-server --stdio
```

The server talks over standard input and output only. Editor setup is described in [docs/03-language-server.md](https://github.com/farhnkrnapratma/mdrs/blob/main/docs/03-language-server.md).

Licensed under either of MIT or Apache-2.0, at your option.
