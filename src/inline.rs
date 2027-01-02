use pulldown_cmark::{CowStr, Event, LinkType, Tag, TagEnd};

use crate::markdown::ResolvedOptions;
use crate::sanitize::{escape_html, sanitize_url};

pub(crate) const EXTERNAL_LINK_SVG: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\" class=\"mdrs-icon mdrs-icon-external-link\"><path d=\"M7 7h10v10\"/><path d=\"M7 17 17 7\"/></svg>";

fn escape_url(value: &str) -> String {
    escape_html(value)
}

fn is_internal(href: &str, options: &ResolvedOptions) -> bool {
    url::Url::parse(href).is_ok_and(|url| {
        options
            .internal_origins
            .contains(&url.origin().ascii_serialization())
    })
}

fn is_external(href: &str, options: &ResolvedOptions) -> bool {
    let lower = href.get(..8).unwrap_or(href).to_ascii_lowercase();
    (lower.starts_with("http://") || lower.starts_with("https://")) && !is_internal(href, options)
}

fn title_attr(title: &str) -> String {
    if title.is_empty() {
        String::new()
    } else {
        format!(" title=\"{}\"", escape_html(title))
    }
}

fn is_video(href: &str) -> bool {
    let path = href
        .split(['?', '#'])
        .next()
        .unwrap_or(href)
        .to_ascii_lowercase();
    path.ends_with(".mp4") || path.ends_with(".webm")
}

fn is_post_image(href: &str) -> bool {
    let Some(rest) = href.strip_prefix("https://") else {
        return false;
    };
    let Some((host, path)) = rest.split_once('/') else {
        return false;
    };
    let slug = |part: &str| {
        !part.is_empty()
            && part
                .chars()
                .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
    };
    let uuid = |part: &str| {
        part.len() == 36
            && part
                .chars()
                .all(|ch| ch.is_ascii_digit() || ('a'..='f').contains(&ch) || ch == '-')
    };
    let parts: Vec<&str> = path.split('/').collect();
    let image = |name: &str| name.strip_suffix(".avif").is_some_and(slug);
    !host.is_empty()
        && !host.contains(['?', '#'])
        && match parts.as_slice() {
            ["blog", post, "images", name] => slug(post) && image(name),
            ["staging", "blog", post, "images", name] => uuid(post) && image(name),
            _ => false,
        }
}

fn image_html(href: &str, alt: &str, title: &str) -> String {
    let alt = escape_html(alt);
    let Some(href) = sanitize_url(href) else {
        return alt;
    };
    let src = escape_url(href);
    let title = title_attr(title);
    if is_video(href) {
        let label = if alt.is_empty() {
            String::new()
        } else {
            format!(" aria-label=\"{alt}\"")
        };
        return format!(
            "<video controls preload=\"metadata\" playsinline src=\"{src}\"{title}{label}></video>"
        );
    }
    if is_post_image(href) {
        let webp = escape_url(&format!("{}.webp", href.trim_end_matches(".avif")));
        return format!(
            "<picture><source srcset=\"{src}\" type=\"image/avif\"><img src=\"{webp}\" alt=\"{alt}\"{title} loading=\"lazy\" decoding=\"async\"></picture>"
        );
    }
    format!("<img src=\"{src}\" alt=\"{alt}\"{title} loading=\"lazy\" decoding=\"async\">")
}

pub(crate) fn map_inline<'a>(
    events: impl Iterator<Item = Event<'a>>,
    options: &ResolvedOptions,
) -> Vec<Event<'a>> {
    let mut out = Vec::new();
    let mut links = Vec::new();
    let mut image: Option<(String, String, String)> = None;
    let mut code_block = false;
    let mut html_link = false;
    for event in events {
        if let Some((_, alt, _)) = image.as_mut() {
            match event {
                Event::End(TagEnd::Image) => {
                    if let Some((href, alt, title)) = image.take() {
                        out.push(Event::InlineHtml(CowStr::from(image_html(
                            &href, &alt, &title,
                        ))));
                    }
                }
                Event::Text(text) | Event::Code(text) => alt.push_str(&text),
                _ => {}
            }
            continue;
        }
        match event {
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                ..
            }) => {
                let dest = if link_type == LinkType::Email {
                    format!("mailto:{dest_url}")
                } else {
                    dest_url.to_string()
                };
                let href = sanitize_url(&dest).unwrap_or("#").to_owned();
                let external = is_external(&href, options);
                let mut tag = format!("<a href=\"{}\"{}", escape_url(&href), title_attr(&title));
                if external {
                    tag.push_str(" target=\"_blank\" rel=\"noopener noreferrer\" class=\"mdrs-external-link\"");
                }
                tag.push('>');
                links.push(external);
                out.push(Event::InlineHtml(CowStr::from(tag)));
            }
            Event::End(TagEnd::Link) => {
                let icon = if links.pop().unwrap_or(false) {
                    EXTERNAL_LINK_SVG
                } else {
                    ""
                };
                out.push(Event::InlineHtml(CowStr::from(format!("{icon}</a>"))));
            }
            Event::Start(Tag::Image {
                dest_url, title, ..
            }) => {
                image = Some((dest_url.to_string(), String::new(), title.to_string()));
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                code_block = true;
                out.push(Event::Start(Tag::CodeBlock(kind)));
            }
            Event::End(TagEnd::CodeBlock) => {
                code_block = false;
                out.push(Event::End(TagEnd::CodeBlock));
            }
            Event::InlineHtml(html) => {
                let lower = html.to_ascii_lowercase();
                if !html_link && lower.starts_with("<a ") {
                    html_link = true;
                } else if html_link && lower.starts_with("</a>") {
                    html_link = false;
                }
                out.push(Event::InlineHtml(html));
            }
            Event::Text(text) if links.is_empty() && !code_block && !html_link => {
                autolink(&text, options, &mut out)
            }
            other => out.push(other),
        }
    }
    out
}

fn is_email_local(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '+' | '-')
}

fn is_domain_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_')
}

fn email_at(text: &str, start: usize) -> Option<usize> {
    let local = text[start..].find(|ch| !is_email_local(ch))? + start;
    if local == start || !text[local..].starts_with('@') {
        return None;
    }
    let bytes = text.as_bytes();
    let mut index = local + 1;
    let label = text[index..]
        .find(|ch| !is_domain_char(ch))
        .map_or(text.len(), |end| index + end);
    if label == index {
        return None;
    }
    index = label;
    let mut end = None;
    while bytes.get(index) == Some(&b'.') {
        let segment_end = text[index + 1..]
            .find(|ch| !is_domain_char(ch))
            .map_or(text.len(), |offset| index + 1 + offset);
        let segment = &text[index + 1..segment_end];
        let Some(last) = segment.rfind(|ch: char| ch.is_ascii_alphanumeric()) else {
            break;
        };
        end = Some(index + 1 + last + 1);
        if last + 1 < segment.len() {
            break;
        }
        index = segment_end;
    }
    let end = end?;
    (!matches!(bytes.get(end), Some(b'-' | b'_'))).then_some(end)
}

fn backpedal(mut candidate: &str) -> &str {
    loop {
        let trimmed = backpedal_once(candidate);
        if trimmed.len() == candidate.len() {
            return candidate;
        }
        candidate = trimmed;
    }
}

fn backpedal_once(candidate: &str) -> &str {
    let chars: Vec<(usize, char)> = candidate.char_indices().collect();
    let len = chars.len();
    let offset = |position: usize| {
        chars
            .get(position)
            .map_or(candidate.len(), |(index, _)| *index)
    };
    let trailing_entity = |position: usize| {
        let rest = &candidate[offset(position) + 1..];
        rest.strip_suffix(';').is_some_and(|name| {
            !name.is_empty() && name.chars().all(|ch| ch.is_ascii_alphanumeric())
        })
    };
    let mut reach = vec![false; len + 1];
    reach[0] = true;
    let mut best = 0;
    for start in 0..len {
        if !reach[start] {
            continue;
        }
        let ch = chars[start].1;
        if !"?!.,:;*_'\"~()&".contains(ch) {
            let mut end = start;
            while end < len && !"?!.,:;*_'\"~()&".contains(chars[end].1) {
                end += 1;
                reach[end] = true;
            }
        } else if ch == '(' {
            if let Some(close) = (start + 1..len).find(|&position| chars[position].1 == ')') {
                reach[close + 1] = true;
            }
        } else if ch == '&' && !trailing_entity(start) {
            reach[start + 1] = true;
        }
        if "?!.,:;*_'\"~)".contains(ch) {
            let mut end = start;
            while end < len && "?!.,:;*_'\"~)".contains(chars[end].1) {
                end += 1;
                if end != len {
                    reach[end] = true;
                }
            }
        }
        best = best.max(
            (start + 1..=len)
                .filter(|&position| reach[position])
                .max()
                .unwrap_or(0),
        );
    }
    &candidate[..offset(best)]
}

fn url_at(text: &str, start: usize) -> Option<(usize, String)> {
    let rest = &text[start..];
    let prefix = ["https://", "http://", "ftp://", "www."]
        .into_iter()
        .find(|prefix| {
            rest.get(..prefix.len())
                .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
        })?;
    let body = &rest[prefix.len()..];
    let host = body
        .find(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '-' || ch == '.'))
        .unwrap_or(body.len());
    if host == 0 || body.starts_with('.') {
        return None;
    }
    let tail = body[host..]
        .find(|ch: char| ch.is_whitespace() || ch == '<')
        .map_or(body.len(), |end| host + end);
    let candidate = backpedal(&rest[..prefix.len() + tail]);
    let href = if prefix.eq_ignore_ascii_case("www.") {
        format!("http://{candidate}")
    } else {
        candidate.to_owned()
    };
    Some((start + candidate.len(), href))
}

fn link_html(href: &str, text: &str, options: &ResolvedOptions) -> String {
    let href = sanitize_url(href).unwrap_or("#");
    let text = escape_html(text);
    if is_external(href, options) {
        format!(
            "<a href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\" class=\"mdrs-external-link\">{text}{EXTERNAL_LINK_SVG}</a>",
            escape_url(href)
        )
    } else {
        format!("<a href=\"{}\">{text}</a>", escape_url(href))
    }
}

pub(crate) fn autolink<'a>(text: &str, options: &ResolvedOptions, out: &mut Vec<Event<'a>>) {
    let mut plain = 0;
    let mut index = 0;
    while index < text.len() {
        let previous = text[..index].chars().next_back();
        let found = url_at(text, index).or_else(|| {
            previous
                .is_none_or(|ch| !is_email_local(ch))
                .then(|| email_at(text, index))
                .flatten()
                .map(|end| (end, format!("mailto:{}", &text[index..end])))
        });
        match found {
            Some((end, href)) => {
                if plain < index {
                    out.push(Event::Text(CowStr::from(text[plain..index].to_owned())));
                }
                out.push(Event::InlineHtml(CowStr::from(link_html(
                    &href,
                    &text[index..end],
                    options,
                ))));
                index = end;
                plain = end;
            }
            None => index += text[index..].chars().next().map_or(1, char::len_utf8),
        }
    }
    if plain < text.len() {
        out.push(Event::Text(CowStr::from(text[plain..].to_owned())));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{RenderOptions, render_markdown};

    #[test]
    fn autolinks_bare_urls_and_emails_outside_code() {
        let html = render_markdown(
            "Visit https://example.com/a_(b)?, www.example.org. or mail a.b+c@ex-ample.co.uk!\n\n```\nhttps://example.com\n```\n\n`https://example.com`",
        )
        .expect("render");
        assert!(html.contains("<a href=\"https://example.com/a_(b)\""));
        assert!(html.contains("<a href=\"http://www.example.org\""));
        assert!(html.contains("<a href=\"mailto:a.b+c@ex-ample.co.uk\">a.b+c@ex-ample.co.uk</a>!"));
        assert!(html.contains("<pre><code>https://example.com\n</code></pre>"));
        assert!(html.contains("<code>https://example.com</code>"));
    }

    #[test]
    fn leaves_text_that_only_looks_like_a_link() {
        let html =
            render_markdown("www. and https://. and x@y and a@b.c_ and z@q.").expect("render");
        assert!(!html.contains("<a"));
    }

    #[test]
    fn backpedals_trailing_punctuation_entities_and_parentheses() {
        assert_eq!(backpedal("https://a.b/c)."), "https://a.b/c");
        assert_eq!(backpedal("https://a.b/(c)d"), "https://a.b/(c)d");
        assert_eq!(backpedal("https://a.b/c&amp;"), "https://a.b/c");
        assert_eq!(backpedal("https://a.b/c&d"), "https://a.b/c&d");
        assert_eq!(backpedal("https://a.b/c(d"), "https://a.b/c");
        assert_eq!(backpedal("..."), "");
    }

    #[test]
    fn renders_internal_and_blocked_links_without_new_tab_attributes() {
        let options = ResolvedOptions::new(&RenderOptions {
            internal_origins: vec!["https://example.com".into()],
            ..RenderOptions::default()
        });
        assert_eq!(
            link_html("https://example.com/x", "x", &options),
            "<a href=\"https://example.com/x\">x</a>"
        );
        assert_eq!(
            link_html("javascript:alert(1)", "x", &options),
            "<a href=\"#\">x</a>"
        );
        assert!(!is_post_image("https://"));
        assert!(!is_post_image("https://host"));
        assert_eq!(image_html("javascript:x", "alt", ""), "alt");
        assert!(image_html("/clip.mp4", "", "").contains(
            "<video controls preload=\"metadata\" playsinline src=\"/clip.mp4\"></video>"
        ));
    }

    #[test]
    fn renders_post_images_emails_and_trailing_text() {
        let render = |markdown: &str| render_markdown(markdown).expect("render");
        assert!(
            render("![a `b` c](https://cdn.example/blog/my-post/images/cover.avif)").contains(
                "<img src=\"https://cdn.example/blog/my-post/images/cover.webp\" alt=\"a b c\""
            )
        );
        assert!(render(
            "![s](https://cdn.example/staging/blog/0123abcd-0123-4567-89ab-0123456789ab/images/x-1.avif)"
        )
        .contains("<picture>"));
        assert!(
            !render("![n](https://cdn.example/blog/Bad_Post/images/cover.avif)")
                .contains("<picture>")
        );
        assert!(render("<a@b.example>").contains("<a href=\"mailto:a@b.example\">a@b.example</a>"));
        let html = render("mail a@.example and a@b.example.");
        assert!(html.contains("mail a@.example and <a href=\"mailto:a@b.example\">"));
        assert!(html.ends_with("</a>.</p>\n"));
        assert!(render("see https://example.com/x, then text").contains("</a>, then text</p>"));
        assert!(render("![*a* b](https://e.example/x.png)").contains("alt=\"a b\""));
        assert!(render("www.- and https://-").contains("<a href=\"https://-\""));
        assert!(render("end https://example.com").contains("</svg></a></p>"));
    }
}
