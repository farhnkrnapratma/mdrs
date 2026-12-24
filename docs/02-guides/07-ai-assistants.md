# AI assistants

Two packages teach an AI assistant to write MDRS: an agent skill, which needs nothing running, and an MCP server, which can also check and render documents.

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
