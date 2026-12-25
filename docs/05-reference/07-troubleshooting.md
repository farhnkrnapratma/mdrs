# Troubleshooting

Common problems with installing, rendering, styling and browsers, each with its cause and fix. Each guide also ends with the problems that belong to its task.

## Installing

**`cargo install mdrs-language-server` says it cannot find the crate.**
Every MDRS version is a pre-release, and `cargo install` skips pre-releases unless you name one. Run `cargo install mdrs-language-server --version <version>` with the latest version from [crates.io](https://crates.io/crates/mdrs-language-server).

**`npm install` succeeds but importing `@mdrs/core` fails with a missing native module.**
The addon for your platform is an optional dependency. Installing with `--omit=optional` (or `--no-optional`) skips it, and so can a lockfile created on another platform. Reinstall without that flag, or delete the lockfile entry and install again. On a platform with no prebuilt addon, use `@mdrs/core/lazy` ([Installation](../01-getting-started/01-installation.md#supported-platforms)).

**`mdrs-language-server` from `@mdrs/cli` says its binary is not installed.**
The same cause: reinstall `@mdrs/cli` without `--omit=optional`, or install the server with Cargo.

## Rendering

**A value shows as `[define error]`.**
Hover it: the `title` attribute names the problem, such as `'name' is undefined`. A variable is undefined when its definition failed, for example because its `get()` request failed, or when the `:::define` block does not declare it. `validateDefineForSave` and the [language server](../03-language-server.md) report the cause, including the fetcher's own error message.

**`${name}` shows up literally.**
Interpolation only works in a document with a `:::define` block, so plain Markdown that happens to contain `${…}` is left alone. Add the block, or check that it is the first thing after the frontmatter ([Variables](../04-syntax/02-extensions/13-variables.md)).

**A `:::` directive renders as plain text.**
The name is unknown, or the block is not closed, or it is nested deeper than 16 levels. The language server marks each case.

**Every `get()` fails.**
`renderMarkdown` and `prepareMarkdownPage` have no fetcher. Use the `WithFetcher` or `WithResponses` form ([Live data](../02-guides/02-live-data.md)). Also check that the URL uses `https` and a public host: `checkGetUrl(url)` tells you why a URL is refused.

**Rendering throws `Markdown document is too large`.**
The input is over 500,000 characters, or the HTML would be over 2,000,000. Split the document ([Limits](06-limits.md)).

## Styling

**The output has no styling.**
The renderer emits classes, not styles. Wrap the HTML in `<div class="mdrs">` and load `mdrs.css` from `@mdrs/dom`, or your own stylesheet ([Rendering pages](../02-guides/01-rendering-pages.md#styling-the-output)).

**Math shows as broken text.**
Load the KaTeX stylesheet and fonts on the page.

**Icons from Bootstrap Icons show as empty boxes.**
Load the Bootstrap Icons font stylesheet. Lucide icons are inline SVG and need nothing.

**My own classes or ids disappeared from raw HTML.**
The sanitizer keeps only `mdrs-*` and a few third-party classes, and ids that start with `mdrs-` ([Security](../06-explanation/01-security.md)). Style the generated `mdrs-*` classes instead.

**Tabs and copy buttons do nothing.**
They need the enhancers from `@mdrs/dom` in the browser ([Rendering pages](../02-guides/01-rendering-pages.md#interactive-parts)).

**A link to a heading does not scroll.**
Heading ids carry the `mdrs-` prefix. Links inside the document are rewritten by `prepareMarkdownPage`; links from elsewhere need the prefix, or the hash enhancer from `@mdrs/dom`.

## Browsers

**`load()` fails in Node.js.**
Node.js cannot fetch the module from a `file:` URL. Use the native `@mdrs/core`, or pass the module bytes to `load()` ([Browsers and WebAssembly](../02-guides/03-browsers-and-webassembly.md#loading-on-demand)).

**The bundle is large.**
The full module is about 1.8 MB gzipped. Load it on demand with `@mdrs/core/lazy`, or use `@mdrs/core/sanitize` if you only clean HTML.

## See also

- [Limits](06-limits.md)
- [Language server](../03-language-server.md)

---

[← Limits](06-limits.md) · [Documentation index](../README.md) · [Explanation →](../06-explanation/README.md)
