use std::fmt::Write as _;

const ICONS: &str = r#"<span class="mdrs-details-icon" aria-hidden="true"><svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="mdrs-icon mdrs-icon-chevrons-up-down"><path d="m7 15 5 5 5-5"/><path d="m7 9 5-5 5 5"/></svg><svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="mdrs-icon mdrs-icon-chevrons-down-up"><path d="m7 20 5-5 5 5"/><path d="m7 4 5 5 5-5"/></svg></span>"#;

fn split_summary(inner: &str) -> (&str, &str, &str) {
    let trimmed = inner.trim_start();
    let summary = trimmed.strip_prefix("<summary").and_then(|rest| {
        let attrs_end = rest.find('>')?;
        let body = &rest[attrs_end + 1..];
        let close = body.find("</summary>")?;
        Some((
            &rest[..attrs_end],
            body[..close].trim(),
            body[close + "</summary>".len()..].trim(),
        ))
    });
    summary.unwrap_or(("", "Details", inner))
}

pub(crate) fn parse_details_blocks(html: &str) -> String {
    let mut output = String::with_capacity(html.len());
    let mut cursor = 0;
    while let Some(relative) = html[cursor..].find("<details") {
        let start = cursor + relative;
        output.push_str(&html[cursor..start]);
        let Some(open_end) = html[start..].find('>').map(|end| start + end) else {
            output.push_str(&html[start..]);
            return output;
        };
        let attrs = &html[start + "<details".len()..open_end];
        let mut depth = 1;
        let mut position = open_end + 1;
        let close = loop {
            let Some(next_close) = html[position..].find("</details>").map(|at| position + at)
            else {
                break None;
            };
            match html[position..].find("<details").map(|at| position + at) {
                Some(next_open) if next_open < next_close => {
                    depth += 1;
                    position = next_open + "<details".len();
                }
                _ => {
                    depth -= 1;
                    if depth == 0 {
                        break Some(next_close);
                    }
                    position = next_close + "</details>".len();
                }
            }
        };
        let Some(close) = close else {
            output.push_str(&html[start..]);
            return output;
        };
        let (summary_attrs, title, body) = split_summary(html[open_end + 1..close].trim());
        let _ = write!(
            output,
            "<details{attrs} class=\"mdrs-details\"><summary{summary_attrs} class=\"mdrs-details-summary\"><span class=\"mdrs-details-title\">{title}</span>{ICONS}</summary><div class=\"mdrs-details-body\">{}</div></details>",
            parse_details_blocks(body)
        );
        cursor = close + "</details>".len();
    }
    output.push_str(&html[cursor..]);
    output
}

#[cfg(test)]
mod tests {
    use super::parse_details_blocks;

    #[test]
    fn wraps_nested_details_and_defaults_the_summary() {
        let html = parse_details_blocks(
            "a<details open><summary id=\"s\">Outer</summary><p>x</p><details>inner</details></details>b",
        );
        assert!(html.starts_with("a<details open class=\"mdrs-details\"><summary id=\"s\" class=\"mdrs-details-summary\"><span class=\"mdrs-details-title\">Outer</span>"));
        assert!(html.contains("<span class=\"mdrs-details-title\">Details</span>"));
        assert!(
            html.ends_with(
                "<div class=\"mdrs-details-body\">inner</div></details></div></details>b"
            )
        );
    }

    #[test]
    fn leaves_unclosed_details_alone() {
        assert_eq!(parse_details_blocks("<details"), "<details");
        assert_eq!(parse_details_blocks("<details><p>x"), "<details><p>x");
        assert_eq!(
            parse_details_blocks("<details><summary>s"),
            "<details><summary>s"
        );
    }
}
