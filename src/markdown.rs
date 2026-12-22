use std::fmt::Write;

use pulldown_cmark::{Options, Parser, html};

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
) -> Result<String, RenderError> {
    let source = preprocess_extensions(markdown);
    let (text, mut math) = crate::math::extract(&source);
    let text = resolve(&text);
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
    crate::math::restore(&html, &math)
}

pub(crate) fn frontmatter_length(source: &str) -> usize {
    let body = source.strip_prefix('\u{feff}').unwrap_or(source);
    let Some(header) = body.strip_prefix("---") else {
        return 0;
    };
    let header = header.trim_start_matches([' ', '\t']);
    let Some(content) = header
        .strip_prefix("\r\n")
        .or_else(|| header.strip_prefix('\n'))
    else {
        return 0;
    };
    let start = source.len() - content.len();
    for (offset, _) in content.match_indices('\n') {
        let line = &source[start + offset + 1..];
        let Some(rest) = line
            .strip_prefix("---")
            .or_else(|| line.strip_prefix("..."))
        else {
            continue;
        };
        let rest = rest.trim_start_matches([' ', '\t']);
        if rest.is_empty() {
            return source.len();
        }
        if let Some(after) = rest
            .strip_prefix("\r\n")
            .or_else(|| rest.strip_prefix('\n'))
        {
            return source.len() - after.len();
        }
    }
    0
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
        .into_iter(),
    );
    output
}

pub(crate) fn restore_extensions(html: &str) -> Result<String, RenderError> {
    if !html.contains("<h2>References</h2>")
        && !html.contains("<details")
        && !html.contains("<div class=\"mdrs-steps\"")
        && !html.contains("<p>REFERENCESPLACEMENT</p>")
    {
        return Ok(html.to_owned());
    }
    let output = html.to_owned();
    let output = crate::details::parse_details_blocks(&output);
    let output = crate::steps::parse_steps(&output);
    let output = output.replace(
        "<h2>References</h2>",
        "<h2><span class=\"mdrs-references\">References</span></h2>",
    );
    Ok(output.replace(
        "<p>REFERENCESPLACEMENT</p>",
        "<section class=\"mdrs-references\"><h2>References</h2></section>",
    ))
}

pub(crate) fn mark_references(html: &str) -> String {
    if !html.contains("<h2>References</h2>") {
        return html.to_owned();
    }
    html.replace(
        "<h2>References</h2>",
        "<h2><span class=\"mdrs-references\">References</span></h2>",
    )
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

fn preprocess_extensions(source: &str) -> String {
    let mut output = Vec::new();
    let mut lines = source.lines().peekable();
    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        if trimmed.eq_ignore_ascii_case(":::references") {
            let mut definitions = Vec::new();
            for next in lines.by_ref() {
                if next.trim() == ":::" {
                    break;
                }
                definitions.push(next);
            }
            output.push(String::new());
            output.push("REFERENCESPLACEMENT".to_owned());
            output.push(String::new());
            output.extend(definitions.into_iter().map(str::to_owned));
        } else {
            output.push(line.to_owned());
        }
    }
    output.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_frontmatter_like_typescript() {
        assert_eq!(frontmatter_length("---\na: 1\n---\nBody"), 13);
        assert_eq!(frontmatter_length("\u{feff}--- \r\na\r\n...\r\nB"), 17);
        assert_eq!(frontmatter_length("---\na\n---"), 9);
        assert_eq!(frontmatter_length("---\n---\n"), 0);
        assert_eq!(frontmatter_length("---\n\n---x\n--- \n"), 15);
        assert_eq!(frontmatter_length("---x\n---"), 0);
        assert_eq!(frontmatter_length("# Hi"), 0);
    }

    #[test]
    fn leaves_plain_html_alone() {
        assert_eq!(restore_extensions("<p>plain</p>").unwrap(), "<p>plain</p>");
    }

    #[test]
    fn preprocesses_extension_blocks() {
        let source = ":::references\n[1]: x\n:::\ntail";
        let output = preprocess_extensions(source);
        assert!(output.contains("REFERENCESPLACEMENT"));
        assert!(output.ends_with("[1]: x\ntail"));
    }

    #[test]
    fn marks_references_headings() {
        assert_eq!(mark_references("<p>x</p>"), "<p>x</p>");
        assert!(mark_references("<h2>References</h2>").contains("mdrs-references"));
    }
}
