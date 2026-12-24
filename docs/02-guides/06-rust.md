# Using MDRS from Rust

The crate `mdrs` is the renderer itself; the npm package wraps it. The full API is on [docs.rs](https://docs.rs/mdrs), and the [Rust API](../05-reference/02-rust-api.md) page lists it next to the JavaScript names.

```sh
cargo add mdrs
```

## Prerequisites

- Rust 1.85 or newer and a Cargo project with `mdrs` added ([Installation](../01-getting-started/01-installation.md#rust)).

## Render

```rust
use mdrs::{Diagrams, RenderOptions, prepare_markdown_page, render_markdown, render_markdown_with_options};

fn main() -> Result<(), mdrs::RenderError> {
    let html = render_markdown("# Hello")?;

    let options = RenderOptions {
        internal_origins: vec!["https://example.com".into()],
        diagrams: Diagrams::Placeholder,
    };
    let html = render_markdown_with_options("[Home](https://example.com)", &options)?;

    let page = prepare_markdown_page("## Install\n\nRun it.", &options)?;
    for heading in &page.headings {
        println!("{} {} {}", heading.level, heading.id, heading.text);
    }
    Ok(())
}
```

`RenderOptions::default()` has no internal origins and draws diagrams with pelers.

## Errors

Rendering returns `Result<_, RenderError>`:

| Variant | When |
| --- | --- |
| `DocumentTooLarge { actual, maximum }` | The input is longer than `MAX_DOCUMENT_LENGTH` (500,000), or the expanded or rendered output is longer than `MAX_RENDERED_OUTPUT_LENGTH` (2,000,000). Lengths count UTF-16 code units, like a JavaScript string's `length` |
| `InvalidDocument(message)` | The document breaks a structural rule, such as two `:::references` blocks |

`RenderError` implements `std::error::Error` and `Display`. Problems inside a document, such as an undefined variable, are not errors: they render as `[define error]` markers.

## Live data with a `Fetcher`

`get()` calls go to a `Fetcher`. Any closure `Fn(&str) -> Result<serde_json::Value, String>` is one:

```rust
use mdrs::{RenderOptions, render_markdown_with_fetcher};
use serde_json::json;

let fetcher = |url: &str| -> Result<serde_json::Value, String> {
    match url {
        "https://api.example.com/user.json" => Ok(json!({ "name": "Ada" })),
        _ => Err(format!("unknown URL {url}")),
    }
};
let html = render_markdown_with_fetcher(
    ":::define\nname: get('https://api.example.com/user.json', '.name')\n:::\n\nHello ${name}!",
    &fetcher,
    &RenderOptions::default(),
)?;
assert_eq!(html, "<p>Hello Ada!</p>\n");
```

The renderer checks each URL before calling the fetcher and asks for each URL once per render, at most ten different URLs. The fetcher runs synchronously; for an async HTTP client, fetch first and answer from a map, or block on the request. `NoFetcher` fails every call. On a server, apply the same rules as in [Live data](02-live-data.md#a-safe-fetcher-on-a-server): resolve the name yourself, refuse private addresses and redirects, and limit time and size.

`get_urls(markdown, &fetcher)` lists the URLs a document reaches, and `validate_define_for_save(markdown, &fetcher)` returns every problem as a `DefineIssue` with a `message` and an optional `key`.

## Features

| Feature | Adds |
| --- | --- |
| (none) | The renderer, the sanitizer and every function on this page |
| `language` | `mdrs::language`: the analysis behind the language server (diagnostics, completion, hover, symbols, folding, navigation) |
| `napi`, `wasm`, `wasm-sanitize`, `wasm-language` | The bindings used to build the npm package; not for direct use |

## Troubleshooting

| Problem | Fix |
| --- | --- |
| `cargo add mdrs` picks an unexpected version | Pin an exact version while MDRS is a pre-release |
| The compiler rejects the 2024 edition | Update Rust to 1.85 or newer |
| `mdrs::language` is missing | Enable the `language` feature |

More problems and fixes are in [Troubleshooting](../05-reference/07-troubleshooting.md).

## Next steps

- [AI assistants](07-ai-assistants.md): let an assistant check and render documents.
- [Rust API](../05-reference/02-rust-api.md): every function and type.

## See also

- [Rust API](../05-reference/02-rust-api.md)
- [docs.rs/mdrs](https://docs.rs/mdrs)

---

[← Frontmatter and imports](05-frontmatter-and-imports.md) · [Documentation index](../README.md) · [AI assistants →](07-ai-assistants.md)
