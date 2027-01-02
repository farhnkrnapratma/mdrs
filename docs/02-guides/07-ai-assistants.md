# AI assistants

Two packages teach an AI assistant to write MDRS: an agent skill, which needs nothing running, and an MCP server, which can also check and render documents.

## Prerequisites

- An AI assistant that loads agent skills or MCP servers, such as Claude Code.
- Bun or Node.js 20 or newer to run the MCP server.

## The agent skill

```sh
bunx skills@latest add farhnkrnapratma/mdrs
```

The skill gives the assistant the syntax reference and the conventions for `.mdrs` files. Assistants that support skills, such as Claude Code, load it when they work on an `.mdrs` file or content rendered with MDRS.

## The MCP server

`@mdrs/mcp` is a [Model Context Protocol](https://modelcontextprotocol.io) server. Run it locally over stdio:

```sh
claude mcp add mdrs -- bunx @mdrs/mcp
```

Other clients take the same command (`npx -y @mdrs/mcp` works too) in their MCP configuration. A hosted copy speaks Streamable HTTP:

```sh
claude mcp add --transport http mdrs https://mcp.fkp.my.id/mdrs
```

The hosted copy allows about 20 requests a minute per client and answers `429` beyond that.

### Tools

| Tool | Does |
| --- | --- |
| `check` | Reports syntax problems with line and column, from the same analysis as the language server |
| `render` | Renders a document to sanitized HTML and lists its headings. `get()` values come from an optional `responses` map keyed by URL; nothing is fetched |
| `syntax` | Returns one topic of the syntax reference, or the list of topics |
| `directive` | Describes one directive's attributes and usage, or lists every directive |

The resource `mdrs://syntax` holds the whole syntax reference.

A good loop for an assistant: write the document, call `check` until it reports nothing, then `render` to see the result.

## Troubleshooting

| Problem | Fix |
| --- | --- |
| The assistant does not know the syntax | Install the skill in the project, or add the MCP server and ask the assistant to call `syntax` |
| `bunx @mdrs/mcp` exits at once | It is a stdio server: run it from your assistant's MCP configuration, not in a terminal |

More problems and fixes are in [Troubleshooting](../05-reference/07-troubleshooting.md).

## Next steps

- [Language server](../03-language-server.md): the same checks in your editor.
- [Syntax reference](../04-syntax/README.md): what the assistant learns.

## See also

- [Command line: mdrs-mcp](../05-reference/05-command-line.md#mdrs-mcp)

---

[← Using MDRS from Rust](06-rust.md) · [Documentation index](../README.md) · [Language server →](../03-language-server.md)
