# Live data: `get()`

`get(url, path)` reads one value from a JSON API while the page is rendered. It works in every expression: in `:::define` values, in `${…}`, in [conditionals](16-conditionals.md) and in `? :`. Values are fetched on the server, so readers get finished HTML without a client-side request.

In `${…}`, `get()` needs a document that starts with a non-empty [`:::define`](13-variables.md) block; without one, `${…}` stays plain text. `:::if` conditions can call `get()` without a `:::define` block.

```mdrs
:::define
author: get('https://api.my-site.example/v1/author', '.profile.name')
city: get('https://api.my-site.example/v1/author', '.profile.city')
:::

Written by **${author}** in ${city}.
```

## Arguments

| Argument | Value |
| --- | --- |
| `url` | An `https://` URL without a username or password. The response must have a JSON content type (`application/json` or `…+json`). |
| `path` | A jq-style path to one value in the response. It starts with `.`. |

Both arguments are expressions, so they can be built from variables: ``get(`${api}/author`, '.profile.name')``.

## Paths

Paths follow jq's syntax for selecting a value:

| Path                        | Selects                                    |
| --------------------------- | ------------------------------------------ |
| `.name`                     | The `name` property                        |
| `.profile.name`             | A nested property                          |
| `.items[0]` or `.items.[0]` | The first item of an array                 |
| `.items[0].title`           | A property of an array item                |
| `.["odd-key"]`              | A property whose name is not an identifier |

Given `{ "foo": { "bar": true, "baz": 123 } }`, `.foo.baz` gives `123` and `.foo.bar` gives `true`.

## Values

Each call returns exactly one value, which must be a string, a number or a boolean. Strings and numbers print as text. Numbers keep working in arithmetic and comparisons, and booleans drive conditions directly:

```mdrs
:::if get('https://api.my-site.example/v1/analytics', '.cookies')
This site sets analytics cookies only after you agree in the cookie banner.
:::elif get('https://api.my-site.example/v1/analytics', '.enabled')
This site measures visits with ${get('https://api.my-site.example/v1/analytics', '.name')}, which sets no cookies.
:::else
This site uses no analytics.
:::endif
```

An object, array or `null` at the path is an error: select a scalar inside it instead.

## Rules

- Within one render, each URL is fetched once and its response is reused, however often it is called and with whatever path.
- A document can call `get()` with at most 10 different URLs.
- The URL must be `https`. `localhost`, `*.localhost`, private, loopback, link-local and shared IPv4 ranges, and IPv6 address literals are rejected before the fetcher is called (`check_get_url`).
- The fetcher belongs to the host, which decides the rest: status and content type, size and time limits, credentials and redirects. A fetcher that runs on a server should send no credentials, refuse redirects, and resolve the name itself so a public name that points at a private address is refused too ([Live data guide](../../02-guides/02-live-data.md#a-safe-fetcher-on-a-server)).
- The value is as fresh as the render. A host that stores rendered HTML decides how often to render a live-data document again; `uses_live_data` tells it which documents need that.

## Errors

Errors render the same `[define error]` marker as other [variables](13-variables.md#errors), and block saving.

| Message | Cause |
| --- | --- |
| `get() URL 'x' is not a valid URL` / `must use https` / `must not contain credentials` / `must point to a public host` | The URL is rejected before any request |
| `get() path 'x' must start with '.'` / `Invalid get() path 'x' at position n` | The path is not jq syntax |
| `Property 'x' does not exist` / `Index [n] is out of range` | The response has no value at the path |
| `get('…', '…') must resolve to a string, number or boolean` | The path selects an object, array or `null` |
| `get() received HTTP 404 from …` / `get() requires a JSON response from …` / `get() received invalid JSON from …` | The response is not usable JSON |
| `A document can call get() with at most 10 different URLs` | Too many different URLs |
| `Network access is unavailable in this context.` | The host rendered without a fetcher |

Source: `src/define/evaluate.rs` (`get`), `src/define/fetcher.rs` (`check_get_url`, `MAX_GET_URLS`), `src/lib.rs` (`uses_live_data`).

---

[← Variables](13-variables.md) · [Syntax reference](../README.md) · [Documentation index](../../README.md) · [Escaping →](15-escaping.md)
