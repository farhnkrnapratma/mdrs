use std::fmt::Write;

use pulldown_cmark::{Event, Options, Parser, html};

use crate::RenderError;
use crate::RenderOptions;

use crate::containers;

pub(crate) struct ResolvedOptions {
    pub(crate) internal_origins: Vec<String>,
}

impl ResolvedOptions {
    pub(crate) fn new(options: &RenderOptions) -> Self {
        Self {
            internal_origins: options
                .internal_origins
                .iter()
                .filter_map(|origin| url::Url::parse(origin).ok())
                .map(|url| url.origin().ascii_serialization())
                .collect(),
        }
    }
}

pub(crate) fn render(
    markdown: &str,
    options: &ResolvedOptions,
    resolve: &dyn Fn(&str) -> String,
) -> Result<(String, Option<String>), RenderError> {
    let (text, mut math) = crate::math::extract(markdown);
    let (text, marker) = crate::references::extract(&resolve(&text))?;
    let prefix = format!(
        "{}{}_",
        crate::placeholders::OPEN,
        crate::define::INTERPOLATION
    );
    for source in math
        .iter_mut()
        .filter(|source| source.source.contains(&prefix))
    {
        source.source = resolve(&source.source);
    }
    let html = render_markdown_fragment(&containers::parse(&text), options);
    Ok((crate::math::restore(&html, &math)?, marker))
}

const PARSER_OPTIONS: Options = Options::from_bits_truncate(
    Options::ENABLE_TABLES.bits()
        | Options::ENABLE_FOOTNOTES.bits()
        | Options::ENABLE_STRIKETHROUGH.bits()
        | Options::ENABLE_TASKLISTS.bits(),
);

pub(crate) fn render_markdown_fragment(markdown: &str, options: &ResolvedOptions) -> String {
    let parser = Parser::new_ext(markdown, PARSER_OPTIONS);
    let mut output = String::new();
    html::push_html(
        &mut output,
        crate::blocks::map_blocks(crate::footnotes::map_footnotes(crate::inline::map_inline(
            pulldown_cmark::TextMergeStream::new(parser),
            options,
        )))
        .into_iter()
        .map(escape_like_marked),
    );
    output
}

fn escape_like_marked(event: Event<'_>) -> Event<'_> {
    match event {
        Event::Text(text) => Event::InlineHtml(crate::sanitize::escape_html(&text).into()),
        Event::Code(code) => Event::InlineHtml(
            format!("<code>{}</code>", crate::sanitize::escape_html(&code)).into(),
        ),
        other => other,
    }
}

pub(crate) fn restore_extensions(html: &str) -> String {
    if !html.contains("<details") && !html.contains("<div class=\"mdrs-steps\"") {
        return html.to_owned();
    }
    crate::steps::parse_steps(&crate::details::parse_details_blocks(html))
}

pub(crate) fn encode_uri_component(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            )
        {
            output.push(byte as char);
        } else {
            output.push('%');
            write!(output, "{byte:02X}").unwrap();
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_plain_html_alone() {
        assert_eq!(restore_extensions("<p>plain</p>"), "<p>plain</p>");
    }
}
