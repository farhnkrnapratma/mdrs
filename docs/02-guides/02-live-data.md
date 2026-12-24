# Live data

A document can read JSON from the web with `get(url, path)` inside its `:::define` block, then show the values anywhere with `${…}`:

```mdrs
:::define
stars: get('https://api.github.com/repos/farhnkrnapratma/mdrs', '.stargazers_count')
:::

MDRS has ${stars} stars.
```

The renderer never makes a network request itself. Your code answers each `get()` call, so you decide what may be fetched and how. The syntax side is described in [Live data](../04-syntax/02-extensions/14-live-data.md); this guide covers the host side.

## Prerequisites

- `@mdrs/core` or the `mdrs` crate [installed](../01-getting-started/01-installation.md).
- For a server-side fetcher: a server runtime with `fetch` (Node.js 20 or newer, Bun or a Worker).

## Three ways to answer `get()`

| You have | Use | Runs |
| --- | --- | --- |
| A function that fetches JSON | `renderMarkdownWithFetcher(source, fetcher)` | Asynchronously |
| Responses you stored earlier | `renderMarkdownWithResponses(source, responsesJson)` | Synchronously |
| Neither | `renderMarkdown(source)` | Every `get()` fails |

Each rendering function has both forms: `prepareMarkdownPageWithFetcher`, `resolveDefinesWithResponses`, and so on.

### With a fetcher

```ts
import { renderMarkdownWithFetcher } from "@mdrs/core";

const html = await renderMarkdownWithFetcher(source, async (url) => {
  const response = await fetch(url, { redirect: "error" });
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  return response.json();
});
```

The fetcher receives the normalized URL and returns the parsed JSON, or throws. The renderer evaluates the document, fetches the URLs it found in parallel, and evaluates again until no new URL appears, so a URL built from another variable or behind a `:::if` is found too. Each URL is fetched once per call.

### With stored responses

```ts
import { renderMarkdownWithResponses } from "@mdrs/core";

const responses = {
  "https://api.github.com/repos/farhnkrnapratma/mdrs": { data: { stargazers_count: 42 } },
  "https://api.example.com/down.json": { error: "Service unavailable" },
};
const html = renderMarkdownWithResponses(source, JSON.stringify(responses));
```

The map is passed as a JSON string. Each key is a URL in the normalized form `checkGetUrl` returns, and each value is `{ "data": … }` or `{ "error": "…" }`. A URL with no entry fails. `getUrls(source, responsesJson)` lists the URLs a document reaches with the responses you already have, so you can fill the map step by step.

## What happens when a request fails

A definition whose `get()` fails is skipped, and every place that uses it renders a `[define error]` marker:

```html
<span class="mdrs-define-error" title="'stars' is undefined">[define error]</span>
```

The page still renders. The fetcher's own message is not shown to readers; `validateDefineForSave` reports it to the author (below).

## Which URLs are allowed

Before your fetcher is called, every URL must:

- use `https`;
- have no user name or password;
- name a public host: not `localhost`, not a private, loopback or link-local IP address.

A document can read at most 10 different URLs. `checkGetUrl(url)` applies the same check and returns the normalized URL, or throws a `DefineError`:

```ts
import { checkGetUrl } from "@mdrs/core";

checkGetUrl("https://API.example.com/a.json"); // "https://api.example.com/a.json"
checkGetUrl("http://localhost/x");             // throws: get() URL 'http://localhost/x' must use https
```

## A safe fetcher on a server

The URL check reads only the text of the URL. A public name can still resolve to a private address, and a public server can redirect to one. A fetcher that runs on your server, where it can reach internal services, must close those gaps itself:

- resolve the name and refuse loopback, private, link-local and carrier-grade NAT (`100.64.0.0/10`) addresses, connecting to the address it checked;
- refuse redirects, or check every redirect target the same way;
- limit the time and the response size.

This fetcher for Node.js does all of that with the standard library:

```ts
import { lookup, type LookupAddress } from "node:dns";
import { get } from "node:https";
import { BlockList, type LookupFunction } from "node:net";

// Loopback, private, link-local, carrier-grade NAT and unspecified addresses.
const blocked = new BlockList();
for (const [network, prefix] of [
  ["0.0.0.0", 8], ["10.0.0.0", 8], ["100.64.0.0", 10], ["127.0.0.0", 8],
  ["169.254.0.0", 16], ["172.16.0.0", 12], ["192.168.0.0", 16],
] as const) blocked.addSubnet(network, prefix, "ipv4");
for (const [network, prefix] of [
  ["::", 127], ["fc00::", 7], ["fe80::", 10],
] as const) blocked.addSubnet(network, prefix, "ipv6");

// Resolves the name once and refuses blocked addresses, so the check and the connection use the same address.
const publicLookup: LookupFunction = (hostname, options, callback) =>
  lookup(hostname, options, (error, address, family) => {
    if (error) return callback(error, address, family);
    const all: LookupAddress[] = Array.isArray(address) ? address : [{ address, family: family ?? 4 }];
    const bad = all.find((a) => blocked.check(a.address, a.family === 6 ? "ipv6" : "ipv4"));
    if (bad) return callback(new Error(`Refusing private address ${bad.address}`), "", 4);
    callback(null, address, family);
  });

/** A `get()` fetcher for a server: public addresses only, no redirects, 5 s and 1 MB limits. */
export function fetchJson(url: string): Promise<unknown> {
  return new Promise((resolve, reject) => {
    const request = get(url, { lookup: publicLookup, timeout: 5000, headers: { accept: "application/json" } }, (response) => {
      if (response.statusCode !== 200) {
        response.resume();
        return reject(new Error(`HTTP ${response.statusCode}`));
      }
      const chunks: Buffer[] = [];
      let size = 0;
      response.on("data", (chunk: Buffer) => {
        size += chunk.length;
        if (size > 1_000_000) request.destroy(new Error("Response too large"));
        else chunks.push(chunk);
      });
      response.on("end", () => {
        try {
          resolve(JSON.parse(Buffer.concat(chunks).toString("utf8")));
        } catch {
          reject(new Error("Response is not JSON"));
        }
      });
    });
    request.on("timeout", () => request.destroy(new Error("Timed out")));
    request.on("error", reject);
  });
}
```

```ts
const html = await renderMarkdownWithFetcher(source, fetchJson);
```

In a browser, the fetcher runs with the reader's own network access, so the address check matters less. Requests still go out from the reader's browser, so mind cross-origin rules and privacy.

## Without network access

`unavailableFetcher()` returns a fetcher that rejects every call with "Network access is unavailable in this context.", for previews or build steps that must not fetch.

## Check a document before saving it

A render only follows the branches that are true right now, and turns problems into markers. Before you store a document, `validateDefineForSave` evaluates every branch, fetches every URL with your fetcher, and returns all problems:

```ts
import { validateDefineForSave } from "@mdrs/core";

const result = await validateDefineForSave(source, fetchJson);
// { ok: false, errors: [{ message: "HTTP 404", key: "stars" }, { message: "'stars' is undefined" }] }
```

Each error has a `message`, and a `key` when it belongs to a `:::define` entry. An editor can show them while the author types; a server can refuse to save until `ok` is `true`.

## Pages that go stale

A stored render of a document that reads live data is a snapshot. `usesLiveData(source)` tells you whether a document calls `get()`, so you can render it again on a schedule or on each request ([Storing rendered HTML](04-storing-rendered-html.md)).

## Troubleshooting

| Problem | Fix |
| --- | --- |
| A value shows as `[define error]` | Hover it: the `title` attribute names the problem. `validateDefineForSave` and the language server report the cause, including your fetcher's error message |
| Every `get()` fails | `renderMarkdown` and `prepareMarkdownPage` have no fetcher. Use the `WithFetcher` or `WithResponses` form, and check the URL with `checkGetUrl(url)` |
| `${name}` shows up literally | Interpolation only works in a document with a `:::define` block. Add the block as the first thing after the frontmatter |
| More than 10 different URLs fail | A document may call `get()` for at most 10 different URLs ([Limits](../05-reference/06-limits.md)) |

More problems and fixes are in [Troubleshooting](../05-reference/07-troubleshooting.md).

## Next steps

- [Storing rendered HTML](04-storing-rendered-html.md): refresh stored renders that read live data.
- [Security](../06-explanation/01-security.md): what stays your job with untrusted documents.

## See also

- [Live data syntax](../04-syntax/02-extensions/14-live-data.md)
- [JavaScript API: Live data](../05-reference/01-javascript-api.md#live-data)
- [Security](../06-explanation/01-security.md)

---

[← Rendering pages](01-rendering-pages.md) · [Documentation index](../README.md) · [Browsers and WebAssembly →](03-browsers-and-webassembly.md)
