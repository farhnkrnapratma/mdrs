#![allow(
    clippy::expect_used,
    reason = "a bench and an example may stop on bad input"
)]
use std::env;
use std::fs;

fn main() {
    let mut args = env::args().skip(1);
    let markdown_path = args.next().expect("usage: showcase_render <markdown>");
    let markdown = fs::read_to_string(markdown_path).expect("read Markdown fixture");
    let fetch = |url: &str| match url {
        "https://api.example/v1/author.json" => Ok(serde_json::json!({
            "profile": { "name": "Ann Example", "siteUrl": "https://example.com" }
        })),
        "https://api.example/v1/blog.json" => Ok(serde_json::json!([
            {"title": "First post", "slug": "first"},
            {"title": "Second post", "slug": "second"},
            {"title": "Third post", "slug": "third"}
        ])),
        _ => Err(format!("No fixture for {url}")),
    };
    let html = mdrs::render_markdown_with_fetcher(
        &markdown,
        &fetch,
        &mdrs::RenderOptions {
            internal_origins: vec!["https://my-site.example".to_owned()],
            diagrams: mdrs::Diagrams::Placeholder,
        },
    )
    .expect("render showcase");
    print!("{html}");
}
