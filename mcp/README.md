# @mdrs/mcp

[Model Context Protocol](https://modelcontextprotocol.io) server for MDRS (Markdown Rich Syntax). It lets an AI assistant check, render and look up MDRS while it writes.

## Use

```sh
bunx @mdrs/mcp
```

The server talks MCP over stdio. Add it to Claude Code with:

```sh
claude mcp add mdrs -- bunx @mdrs/mcp
```

Other clients take the same command (`npx -y @mdrs/mcp` works too) in their MCP server configuration.

A hosted copy speaks Streamable HTTP at `https://mcp.fkp.my.id/mdrs`:

```sh
claude mcp add --transport http mdrs https://mcp.fkp.my.id/mdrs
```

It allows about 20 requests a minute per client IP and 30 a minute in total, and answers 429 beyond that. It runs `src/worker.ts` on Cloudflare Workers; `cf deploy` from this folder publishes it.

## Tools

| Tool | Does |
| --- | --- |
| `check` | Reports syntax problems with line and column, using the language analysis in `@mdrs/core/language` |
| `render` | Renders a document to sanitized HTML with `@mdrs/core` and lists its headings; `get()` values come from the optional `responses` map, keyed by URL, and are never fetched |
| `syntax` | Returns one topic of the syntax reference, or the list of topics |
| `directive` | Describes one directive's attributes and usage, or lists all directives |

The resource `mdrs://syntax` holds the whole syntax reference.

## Skill

The matching agent skill teaches the syntax without a server:

```sh
bunx skills@latest add farhnkrnapratma/mdrs
```

## License

MIT OR Apache-2.0
