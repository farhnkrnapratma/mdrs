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
    for event in events {
        if let Some((_, alt, _)) = image.as_mut() {
            match event {
                Event::End(TagEnd::Image) => {
                    let (href, alt, title) = image.take().expect("image");
                    out.push(Event::InlineHtml(CowStr::from(image_html(
                        &href, &alt, &title,
                    ))));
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
            other => out.push(other),
        }
    }
    out
}
