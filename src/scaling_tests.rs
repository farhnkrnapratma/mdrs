use crate::{RenderOptions, render_markdown_with_options};
use std::time::Instant;

/// The fastest of five renders, in seconds, so a busy machine only ever makes it slower once.
fn fastest(source: &str) -> f64 {
    let options = RenderOptions::default();
    (0..5)
        .map(|_| {
            let start = Instant::now();
            render_markdown_with_options(source, &options).expect("renders");
            start.elapsed().as_secs_f64()
        })
        .fold(f64::INFINITY, f64::min)
}

/// Eight times the input should take about eight times as long. A quadratic pass takes about
/// sixty-four times as long, so the bound of 24 leaves room for noise either way.
#[test]
fn renders_in_linear_time() {
    let units = [
        (":::verbatim\nx\n", 500),
        (":::math\n:::verbatim\nx\n", 500),
        (":::verbatim\nx\n:::\n", 3_000),
        ("<div>\nx\n", 500),
        ("<div></span>", 2_000),
    ];
    for (unit, count) in units {
        let ratio = fastest(&unit.repeat(count * 8)) / fastest(&unit.repeat(count));
        assert!(ratio < 24.0, "{unit:?} grew {ratio:.1}x for 8x the input");
    }
}
