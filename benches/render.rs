#![allow(
    clippy::expect_used,
    reason = "a bench and an example may stop on bad input"
)]
use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};

fn fixtures() -> (String, Vec<String>) {
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("../tests/fixtures/render.json")).expect("fixtures");
    let cases = cases["cases"].as_array().expect("cases");
    let source = |case: &serde_json::Value| case["source"].as_str().expect("source").to_owned();
    let showcase = cases
        .iter()
        .find(|case| case["name"] == "SHOWCASE")
        .map(source)
        .expect("showcase");
    let examples = cases
        .iter()
        .filter(|case| case["name"] != "SHOWCASE")
        .map(source)
        .collect();
    (showcase, examples)
}

fn data(url: &str) -> Result<serde_json::Value, String> {
    Ok(serde_json::json!({ "url": url, "name": "Ada", "posts": [1, 2, 3] }))
}

fn render(criterion: &mut Criterion) {
    let (showcase, examples) = fixtures();
    let options = mdrs::RenderOptions {
        internal_origins: vec!["https://my-site.example".to_owned()],
        diagrams: mdrs::Diagrams::Placeholder,
    };
    let live = ":::define\nname: get('https://api.example/a', '.name')\nposts: get('https://api.example/b', '.posts')\n:::\n\n${name} wrote ${posts.length} posts.\n:::if name == 'Ada'\n${get('https://api.example/' + name, '.name')}\n:::endif\n";
    criterion.bench_function("showcase", |bench| {
        bench.iter(|| mdrs::render_markdown_with_options(black_box(&showcase), &options))
    });
    criterion.bench_function("showcase-with-pelers", |bench| {
        bench.iter(|| mdrs::render_markdown(black_box(&showcase)))
    });
    criterion.bench_function("syntax-guide-examples", |bench| {
        bench.iter(|| {
            for source in &examples {
                black_box(mdrs::render_markdown_with_options(
                    black_box(source),
                    &options,
                ))
                .ok();
            }
        })
    });
    criterion.bench_function("prepare-page-showcase", |bench| {
        bench.iter(|| mdrs::prepare_markdown_page(black_box(&showcase), &options))
    });
    criterion.bench_function("get-urls-live-data", |bench| {
        bench.iter(|| mdrs::get_urls(black_box(live), &data))
    });
}

criterion_group!(benches, render);
criterion_main!(benches);
