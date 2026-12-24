# Language server

`mdrs-language-server` is a [Language Server Protocol](https://microsoft.github.io/language-server-protocol/) server for MDRS. It works in any editor with an LSP client. The same analysis is also available as a library, in Rust and as WebAssembly, so an editor can run it in place.

## Install

```sh
npm install --global @mdrs/cli          # or: bun add --global @mdrs/cli
cargo install mdrs-language-server --version <version>
nix profile install github:farhnkrnapratma/mdrs#mdrs-language-server
```

`@mdrs/cli` installs a prebuilt binary for Linux, macOS and Windows on x64 and arm64. Each GitHub release also attaches those binaries with a `SHA256SUMS` file. On other systems, use `cargo install`. While MDRS is a pre-release, Cargo only installs it with an explicit version: replace `<version>` with the latest one on [crates.io](https://crates.io/crates/mdrs-language-server).

## Features

- **Diagnostics:**
  - unknown, unclosed or stray directives;
  - missing, unknown, duplicate or unquoted attributes;
  - `::tab` placement and empty tab groups;
  - nesting limits;
  - `:::embed` URLs and `:::references` rules;
  - `:::define` placement, empty blocks, invalid or duplicate names, bare names and forward `this.` references;
  - expression syntax errors;
  - `get()` URLs (https only, no credentials) and jq-style paths;
  - undefined variables in `${…}`;
  - unbalanced `:::if`/`:::endif` and `${if}`/`${endif}`;
  - invalid frontmatter YAML.
- **Completion:**
  - directive names with snippets after `:::`;
  - `::tab` inside `:::tabs` and `:::snippets`;
  - the attributes a directive still needs;
  - variables, `this.` entries, keywords, `get()` and literals inside `${…}`, `:::if` conditions and `:::define` values.
- **Hover:** directive documentation with its attribute table, attribute descriptions, a variable's definition, and `get`, `this` and the conditional keywords.
- **Document symbols:** an outline of the `:::define` variables, headings, and nested directives and tabs.
- **Folding:** frontmatter, `:::define`, directives, conditional branches, code fences and heading sections.
- **Navigation:** go to definition, find references and document highlights for variables.

Code spans, fenced code blocks and `:::literal` blocks are left alone, exactly as the renderer does.

The server keeps documents in sync incrementally and publishes diagnostics 150 ms after the last change.

## Editor setup

The server talks over standard input and output only. Associate `*.mdrs` files with the `mdrs` language, then start it with `mdrs-language-server --stdio`. It also takes `--version` and `--help`.

### Neovim

```lua
vim.filetype.add({ extension = { mdrs = 'mdrs' } })

vim.api.nvim_create_autocmd('FileType', {
    pattern = 'mdrs',
    callback = function(args)
        vim.lsp.start({
            name = 'mdrs',
            cmd = { 'mdrs-language-server', '--stdio' },
            root_dir = vim.fs.root(args.buf, { '.git' }),
        })
    end,
})
```

### Helix (`languages.toml`)

```toml
[language-server.mdrs]
command = "mdrs-language-server"
args = ["--stdio"]

[[language]]
name = "mdrs"
scope = "source.mdrs"
file-types = ["mdrs"]
language-servers = ["mdrs"]
grammar = "markdown"
```

### VS Code and VSCodium

Install **MDRS** from the [Visual Studio Marketplace](https://marketplace.visualstudio.com/items?itemName=farhnkrnapratma.mdrs) or [Open VSX](https://open-vsx.org/extension/farhnkrnapratma/mdrs), or a `.vsix` from the [GitHub release](https://github.com/farhnkrnapratma/mdrs/releases). Builds for Linux, macOS and Windows on x64 and arm64 include the server. Elsewhere the extension uses `mdrs-language-server` from `PATH` or the `mdrs.server.path` setting. See [`extensions/vscode`](../extensions/vscode/README.md).

### Zed

Install **MDRS** from the Zed extensions panel. The extension uses `mdrs-language-server` from `PATH`, or downloads the release binary and checks it against `SHA256SUMS`. To start a binary of your own:

```json
{
  "lsp": {
    "mdrs-language-server": {
      "binary": { "path": "/path/to/mdrs-language-server", "arguments": ["--stdio"] }
    }
  }
}
```

## Library

`@mdrs/core/language` runs the analysis without a server, in browsers, Node.js, Bun and Workers. It is a separate WebAssembly module of about 200 KB gzipped. Call `load()` once before anything else: until it resolves, the functions throw and `DIRECTIVES` is empty.

```ts
import { analyze, complete, hover, load } from "@mdrs/core/language";

await load(); // or load(source): a URL, a Response, the bytes or a compiled WebAssembly.Module
const analysis = analyze(":::callout\nBody\n:::");
analysis.diagnostics[0].message; // :::callout requires title="..."
complete(analysis, { line: 0, character: 3 });
```

Node.js cannot fetch the module from a `file:` URL, so pass its bytes:

```ts
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

await load(readFileSync(fileURLToPath(import.meta.resolve("@mdrs/core/language/wasm"))));
```

The module file is exported as `@mdrs/core/language/wasm`. The other functions are `documentSymbols`, `foldingRanges`, `definition`, `references`, `documentHighlights`, `directiveSpec`, `getUrlProblem` and `getPathProblem`. They return the same shapes as the retired `@mdrs/language-server` package.

In Rust, the analysis is `mdrs::language`, behind the `language` feature:

```sh
cargo add mdrs --features language
```

### Syntax highlighting

`@mdrs/core/highlight` exports the MDRS grammar for [highlight.js](https://highlightjs.org). It builds on the Markdown grammar and adds directives, attributes, `:::define` entries, expressions and `${…}` interpolation. Install `highlight.js` 11 alongside it:

```ts
import hljs from "highlight.js";
import { mdrsLanguage } from "@mdrs/core/highlight";

hljs.registerLanguage("mdrs", mdrsLanguage);
hljs.highlight(':::callout title="Note"\nHi ${name}\n:::', { language: "mdrs" });
```

## Migrating from `@mdrs/language-server`

This server replaces the retired Node.js package `@mdrs/language-server`, and gives the same results on about 250 documents and 63,000 cursor positions, except in two ways:

- **YAML errors:** an invalid frontmatter block is still reported, but the message and its position come from a different YAML parser.
- **Transports:** `--node-ipc` and `--socket` are gone; use `--stdio`.
