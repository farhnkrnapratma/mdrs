# Command line

MDRS has no command that renders files; rendering is a library call. Two programs ship for editors and assistants.

## `mdrs-language-server`

```text
Usage: mdrs-language-server [--stdio]

Starts the MDRS language server. Editors usually pass --stdio.

Options:
  --stdio     Talk over standard input and output (the default)
  --version   Print the version
  --help      Print this help
```

- `-v` and `-h` are short forms of `--version` and `--help`.
- Any other option exits with an error: the server only talks over stdio, not sockets, pipes or Node IPC.

Install it with `npm install --global @mdrs/cli` (prebuilt binaries for Linux, macOS and Windows on x64 and arm64), with `cargo install mdrs-language-server --version <version>`, or with Nix. [Language server](../03-language-server.md) covers the features and the editor setup.

## `mdrs-mcp`

The binary of `@mdrs/mcp`. It takes no options and talks the Model Context Protocol over stdio:

```sh
bunx @mdrs/mcp     # or: npx -y @mdrs/mcp
```

[AI assistants](../02-guides/07-ai-assistants.md) lists its tools and the hosted endpoint.

## See also

- [Language server](../03-language-server.md)
- [AI assistants](../02-guides/07-ai-assistants.md)

---

[← Output](04-output.md) · [Documentation index](../README.md) · [Limits →](06-limits.md)
