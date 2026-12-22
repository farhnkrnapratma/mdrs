use std::borrow::Cow;
use std::fmt::Write as _;
const SAFE_URL_SCHEMES: [&str; 4] = ["http", "https", "mailto", "tel"];
const HTML_TAGS: &[&str] = &[
    "a",
    "abbr",
    "b",
    "blockquote",
    "br",
    "button",
    "cite",
    "code",
    "dd",
    "del",
    "details",
    "dfn",
    "div",
    "dl",
    "dt",
    "em",
    "figcaption",
    "figure",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "hr",
    "i",
    "iframe",
    "img",
    "ins",
    "kbd",
    "li",
    "mark",
    "ol",
    "p",
    "picture",
    "pre",
    "q",
    "s",
    "samp",
    "section",
    "small",
    "source",
    "span",
    "strong",
    "sub",
    "summary",
    "sup",
    "table",
    "tbody",
    "td",
    "tfoot",
    "th",
    "thead",
    "time",
    "tr",
    "u",
    "ul",
    "var",
    "video",
];
const SVG_SHAPES: &[&str] = &[
    "path", "circle", "rect", "line", "ellipse", "polyline", "polygon",
];
const MATH_TAGS: &[&str] = &[
    "annotation",
    "math",
    "menclose",
    "mfrac",
    "mi",
    "mmultiscripts",
    "mn",
    "mo",
    "mover",
    "mpadded",
    "mphantom",
    "mprescripts",
    "mroot",
    "mrow",
    "mspace",
    "msqrt",
    "mstyle",
    "msub",
    "msubsup",
    "msup",
    "mtable",
    "mtd",
    "mtext",
    "mtr",
    "munder",
    "munderover",
    "none",
    "semantics",
];
const HTML_VOID: &[&str] = &["br", "hr", "img", "source"];
const DROP_WITH_CONTENT: &[&str] = &[
    "script",
    "style",
    "textarea",
    "title",
    "noscript",
    "template",
    "noembed",
    "noframes",
    "xmp",
    "plaintext",
    "object",
    "embed",
    "applet",
];
const GLOBAL_ATTRS: &[&str] = &[
    "class",
    "role",
    "title",
    "hidden",
    "aria-hidden",
    "aria-label",
    "aria-selected",
    "aria-describedby",
];
const SVG_ATTRS: &[&str] = &[
    "cx",
    "cy",
    "d",
    "fill",
    "height",
    "points",
    "preserveaspectratio",
    "r",
    "rx",
    "ry",
    "stroke",
    "stroke-linecap",
    "stroke-linejoin",
    "stroke-width",
    "viewbox",
    "width",
    "x",
    "x1",
    "x2",
    "xmlns",
    "y",
    "y1",
    "y2",
];
const MATH_ATTRS: &[&str] = &[
    "accent",
    "accentunder",
    "columnalign",
    "columnlines",
    "columnspacing",
    "depth",
    "display",
    "displaystyle",
    "encoding",
    "equalcolumns",
    "equalrows",
    "fence",
    "form",
    "height",
    "largeop",
    "linethickness",
    "lquote",
    "lspace",
    "mathbackground",
    "mathcolor",
    "mathsize",
    "mathvariant",
    "maxsize",
    "minsize",
    "movablelimits",
    "notation",
    "rowalign",
    "rowlines",
    "rowspacing",
    "rquote",
    "rspace",
    "scriptlevel",
    "separator",
    "side",
    "stretchy",
    "symmetric",
    "voffset",
    "width",
    "xmlns",
];
const BOOLEAN_ATTRS: &[&str] = &[
    "hidden",
    "controls",
    "playsinline",
    "allowfullscreen",
    "open",
];
const URL_ATTRS: &[&str] = &["href", "src", "srcset"];
const NAMED_ENTITIES: &[(&str, char)] = &[
    ("amp", '&'),
    ("lt", '<'),
    ("gt", '>'),
    ("quot", '"'),
    ("apos", '\''),
    ("colon", ':'),
    ("tab", '\t'),
    ("newline", '\n'),
    ("nbsp", '\u{a0}'),
    ("sol", '/'),
    ("lpar", '('),
    ("rpar", ')'),
    ("period", '.'),
    ("comma", ','),
    ("semi", ';'),
    ("equals", '='),
    ("num", '#'),
    ("percnt", '%'),
    ("excl", '!'),
    ("quest", '?'),
    ("lsqb", '['),
    ("rsqb", ']'),
];

fn tag_attrs(tag: &str) -> &'static [&'static str] {
    match tag {
        "a" => &["href", "target", "rel"],
        "img" => &["src", "alt", "loading", "decoding", "width", "height"],
        "source" => &["srcset", "type"],
        "video" => &[
            "src",
            "controls",
            "preload",
            "playsinline",
            "width",
            "height",
        ],
        "iframe" => &["src", "loading", "allowfullscreen"],
        "button" => &["type"],
        "ol" => &["start"],
        "td" | "th" => &["align", "colspan", "rowspan"],
        "details" => &["open"],
        "span" => &["style"],
        "time" => &["datetime"],
        _ => &[],
    }
}

fn is_word(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}

pub(crate) fn decode_entities(value: &str) -> Cow<'_, str> {
    if !value.contains('&') {
        return Cow::Borrowed(value);
    }
    let mut out = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        rest = &rest[amp..];
        match decode_entity(rest) {
            Some((ch, used)) => {
                out.push(ch);
                rest = &rest[used..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    Cow::Owned(out)
}

fn decode_entity(text: &str) -> Option<(char, usize)> {
    let body = &text[1..];
    let semi = body.find(';')?;
    let name = &body[..semi];
    let used = semi + 2;
    let code = if let Some(hex) = name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) {
        (1..=6)
            .contains(&hex.len())
            .then(|| u32::from_str_radix(hex, 16).ok())
            .flatten()?
    } else if let Some(dec) = name.strip_prefix('#') {
        ((1..=7).contains(&dec.len()) && dec.bytes().all(|b| b.is_ascii_digit()))
            .then(|| dec.parse().ok())
            .flatten()?
    } else {
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphabetic()) {
            return None;
        }
        let lower = name.to_ascii_lowercase();
        return NAMED_ENTITIES
            .iter()
            .find(|(entity, _)| *entity == lower)
            .map(|(_, ch)| (*ch, used));
    };
    (code > 0)
        .then(|| char::from_u32(code))
        .flatten()
        .map(|ch| (ch, used))
}

pub(crate) fn sanitize_url(href: &str) -> Option<&str> {
    let value = href.trim();
    if value.contains(['\u{e000}', '\u{e001}']) {
        return None;
    }
    let probe: String = decode_entities(value)
        .chars()
        .filter(|&ch| ch as u32 > 32 && ch as u32 != 127)
        .collect();
    let scheme_end = probe.find(':');
    if let Some(end) = scheme_end {
        let scheme = &probe[..end];
        let mut chars = scheme.chars();
        let is_scheme = chars.next().is_some_and(|ch| ch.is_ascii_alphabetic())
            && chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '.' | '-'));
        if is_scheme && !SAFE_URL_SCHEMES.contains(&scheme.to_ascii_lowercase().as_str()) {
            return None;
        }
    }
    Some(value)
}

fn push_attr(out: &mut String, name: &str, value: &str) {
    out.reserve(name.len() + value.len() + 4);
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    let mut rest = value;
    while let Some(at) = rest.find(['&', '<', '>', '"', '\'']) {
        out.push_str(&rest[..at]);
        let ch = rest[at..].chars().next().expect("a matched character");
        push_escaped(out, ch);
        rest = &rest[at + 1..];
    }
    out.push_str(rest);
    out.push('"');
}

fn class_token_allowed(token: &str) -> bool {
    let tail_ok = |suffix: &str, extra: &dyn Fn(char) -> bool| {
        !suffix.is_empty() && suffix.chars().all(extra)
    };
    if token == "mdrs" || token == "katex" || token == "hljs" || token == "bi" {
        return true;
    }
    if let Some(suffix) = token.strip_prefix("mdrs-") {
        return suffix
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
            && suffix
                .chars()
                .last()
                .is_some_and(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit());
    }
    if let Some(suffix) = token
        .strip_prefix("katex-")
        .or_else(|| token.strip_prefix("hljs-"))
    {
        return tail_ok(suffix, &|ch| is_word(ch) || ch == '-');
    }
    if let Some(suffix) = token.strip_prefix("language-") {
        return tail_ok(suffix, &|ch| {
            is_word(ch) || matches!(ch, '+' | '#' | '.' | '-')
        });
    }
    if let Some(suffix) = token.strip_prefix("bi-") {
        return tail_ok(suffix, &|ch| {
            ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-'
        });
    }
    false
}

fn class_token_forbidden(token: &str) -> bool {
    if matches!(token, "fixed" | "absolute" | "sticky") {
        return true;
    }
    if token.starts_with("z-") && token.len() > 2 {
        return true;
    }
    let token = token.strip_prefix('-').unwrap_or(token);
    ["inset", "top", "left", "right", "bottom", "start", "end"]
        .iter()
        .any(|word| {
            token
                .strip_prefix(word)
                .is_some_and(|rest| rest.is_empty() || (rest.len() > 1 && rest.starts_with('-')))
        })
}

fn safe_class(value: &str, in_katex: bool) -> String {
    let mut out = String::with_capacity(value.len());
    for token in value.split_whitespace().filter(|token| {
        if in_katex {
            token.chars().all(|ch| is_word(ch) || ch == '-') && !class_token_forbidden(token)
        } else {
            class_token_allowed(token)
        }
    }) {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(token);
    }
    out
}

fn is_katex_root(value: &str) -> bool {
    value
        .split_whitespace()
        .any(|token| token == "katex" || token == "katex-display")
}

fn style_declaration_allowed(part: &str) -> bool {
    let lower = part.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("position:") {
        return rest.trim_start() == "relative";
    }
    let Some((property, value)) = lower.split_once(':') else {
        return false;
    };
    let sides = |base: &str| {
        property == base
            || ["left", "right", "top", "bottom"].iter().any(|side| {
                property
                    .strip_prefix(base)
                    .and_then(|r| r.strip_prefix('-'))
                    == Some(side)
            })
    };
    let property_ok = matches!(
        property,
        "height"
            | "width"
            | "min-width"
            | "max-width"
            | "top"
            | "bottom"
            | "left"
            | "right"
            | "vertical-align"
            | "color"
    ) || sides("margin")
        || sides("padding")
        || ["top", "bottom", "left", "right"]
            .iter()
            .any(|side| property == format!("border-{side}-width"));
    property_ok
        && !value.is_empty()
        && value
            .chars()
            .all(|ch| is_word(ch) || ch.is_whitespace() || "-+.#%(),".contains(ch))
}

fn safe_style(value: &str) -> String {
    let declarations: Vec<&str> = value
        .split(';')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    if declarations
        .iter()
        .all(|part| style_declaration_allowed(part))
    {
        declarations.join(";")
    } else {
        String::new()
    }
}

fn is_media_url(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with('/')
        || !value.contains(':')
}

fn embed_src_allowed(url: &str) -> bool {
    let id_ok = |id: &str| !id.is_empty() && id.chars().all(|ch| is_word(ch) || ch == '-');
    if let Some(id) = url.strip_prefix("https://www.youtube.com/embed/") {
        return id_ok(id);
    }
    url.strip_prefix("https://codepen.io/").is_some_and(|rest| {
        let rest = rest.strip_suffix("?default-tab=result").unwrap_or(rest);
        rest.split_once("/embed/")
            .is_some_and(|(user, pen)| id_ok(user) && id_ok(pen))
    })
}

fn id_allowed(value: &str) -> bool {
    value.strip_prefix("mdrs-").is_some_and(|rest| {
        !rest.is_empty()
            && rest
                .chars()
                .all(|ch| is_word(ch) || matches!(ch, '%' | '.' | '-'))
    })
}

fn allowed_attr(tag: &str, name: &str) -> bool {
    if GLOBAL_ATTRS.contains(&name) || name == "id" || is_data_attr(name) {
        return true;
    }
    if tag_attrs(tag).contains(&name) {
        return true;
    }
    if tag == "svg" || SVG_SHAPES.contains(&tag) {
        return SVG_ATTRS.binary_search(&name).is_ok();
    }
    MATH_TAGS.binary_search(&tag).is_ok() && MATH_ATTRS.binary_search(&name).is_ok()
}

fn is_data_attr(name: &str) -> bool {
    name.strip_prefix("data-mdrs-").is_some_and(|rest| {
        rest.chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_lowercase())
            && rest.chars().all(|ch| ch.is_ascii_lowercase() || ch == '-')
    })
}

fn is_name_char(ch: char) -> bool {
    !ch.is_whitespace() && !matches!(ch, '"' | '\'' | '<' | '>' | '/' | '=')
}

fn parse_attrs(source: &str) -> Vec<(&str, Option<&str>)> {
    let mut attrs = Vec::new();
    let mut rest = source;
    loop {
        let Some(start) = rest.find(is_name_char) else {
            return attrs;
        };
        rest = &rest[start..];
        let name_end = rest.find(|ch| !is_name_char(ch)).unwrap_or(rest.len());
        let name = &rest[..name_end];
        rest = &rest[name_end..];
        let after_space = rest.trim_start();
        let mut value = None;
        if let Some(after_eq) = after_space.strip_prefix('=') {
            let after_eq = after_eq.trim_start();
            let quoted = |quote: char| {
                after_eq.strip_prefix(quote).and_then(|inner| {
                    inner
                        .find(quote)
                        .map(|end| (&inner[..end], &inner[end + 1..]))
                })
            };
            if let Some((inner, tail)) = quoted('"').or_else(|| quoted('\'')) {
                value = Some(inner);
                rest = tail;
            } else {
                let end = after_eq
                    .find(|ch: char| ch.is_whitespace() || "\"'=<>`".contains(ch))
                    .unwrap_or(after_eq.len());
                value = Some(&after_eq[..end]);
                rest = &after_eq[end..];
            }
        }
        attrs.push((name, value));
    }
}

struct Cleaned {
    drop: bool,
    katex: bool,
}

fn clean_attrs(tag: &str, source: &str, in_katex: bool, out: &mut String) -> Cleaned {
    let mut seen: Vec<Cow<'_, str>> = Vec::new();
    let mut katex = in_katex;
    let mut target = false;
    for (name, value) in parse_attrs(source) {
        let name = if name.bytes().any(|byte| byte.is_ascii_uppercase()) {
            Cow::Owned(name.to_ascii_lowercase())
        } else {
            Cow::Borrowed(name)
        };
        if seen.contains(&name) || name.starts_with("on") || !allowed_attr(tag, &name) {
            continue;
        }
        seen.push(name.clone());
        let raw = decode_entities(value.unwrap_or(""));
        if BOOLEAN_ATTRS.contains(&name.as_ref()) {
            out.push(' ');
            out.push_str(&name);
        } else if URL_ATTRS.contains(&name.as_ref()) {
            let Some(url) = sanitize_url(&raw) else {
                continue;
            };
            if name == "src" && tag != "iframe" && !is_media_url(url) {
                continue;
            }
            if tag == "iframe" && !embed_src_allowed(url) {
                return Cleaned { drop: true, katex };
            }
            push_attr(out, &name, url);
        } else if name == "class" {
            katex = katex || is_katex_root(&raw);
            let value = safe_class(&raw, katex);
            if !value.is_empty() {
                push_attr(out, "class", &value);
            }
        } else if name == "style" {
            let value = safe_style(&raw);
            if !value.is_empty() {
                push_attr(out, "style", &value);
            }
        } else if name == "id" {
            if id_allowed(&raw) {
                push_attr(out, "id", &raw);
            }
        } else if name == "target" {
            target = target || raw == "_blank";
        } else if name == "rel" {
        } else if name == "type" && tag == "button" {
            out.push_str(" type=\"button\"");
        } else if name == "role" {
            if !raw.is_empty() && raw.bytes().all(|b| b.is_ascii_lowercase()) {
                push_attr(out, "role", &raw);
            }
        } else {
            let canonical = match name.as_ref() {
                "viewbox" => "viewBox",
                "preserveaspectratio" => "preserveAspectRatio",
                other => other,
            };
            push_attr(out, canonical, &raw);
        }
    }
    if tag == "a" && target {
        out.push_str(" target=\"_blank\" rel=\"noopener noreferrer\"");
    }
    if tag == "iframe" && !seen.iter().any(|name| name == "src") {
        return Cleaned { drop: true, katex };
    }
    Cleaned { drop: false, katex }
}

fn tag_name_len(text: &str) -> usize {
    let mut chars = text.char_indices();
    match chars.next() {
        Some((_, ch)) if ch.is_ascii_alphabetic() => {}
        _ => return 0,
    }
    chars
        .find(|(_, ch)| !(ch.is_ascii_alphanumeric() || *ch == ':' || *ch == '-'))
        .map_or(text.len(), |(index, _)| index)
}

fn match_close_tag(text: &str) -> Option<(String, usize)> {
    let body = text.strip_prefix("</")?;
    let len = tag_name_len(body);
    if len == 0 {
        return None;
    }
    let after = body[len..].trim_start();
    after.strip_prefix('>')?;
    Some((
        body[..len].to_ascii_lowercase(),
        text.len() - after.len() + 1,
    ))
}

fn match_open_tag(text: &str) -> Option<(String, String, bool, usize)> {
    let body = text.strip_prefix('<')?;
    let len = tag_name_len(body);
    if len == 0 {
        return None;
    }
    let name = body[..len].to_ascii_lowercase();
    let mut rest = &body[len..];
    let attrs_start = rest;
    loop {
        let trimmed = rest.trim_start();
        if trimmed.len() == rest.len() || trimmed.is_empty() || !trimmed.starts_with(is_name_char) {
            break;
        }
        let name_end = trimmed
            .find(|ch| !is_name_char(ch))
            .unwrap_or(trimmed.len());
        let mut after = &trimmed[name_end..];
        let spaced = after.trim_start();
        if let Some(after_eq) = spaced.strip_prefix('=') {
            let after_eq = after_eq.trim_start();
            if let Some(quote) = after_eq
                .chars()
                .next()
                .filter(|ch| *ch == '"' || *ch == '\'')
            {
                let end = after_eq[1..].find(quote)?;
                after = &after_eq[end + 2..];
            } else {
                let end = after_eq
                    .find(|ch: char| ch.is_whitespace() || "\"'=<>`".contains(ch))
                    .unwrap_or(after_eq.len());
                if end == 0 {
                    return None;
                }
                after = &after_eq[end..];
            }
        }
        rest = after;
    }
    let attrs = attrs_start[..attrs_start.len() - rest.len()].to_owned();
    let rest = rest.trim_start();
    let (self_closing, rest) = match rest.strip_prefix('/') {
        Some(tail) => (true, tail),
        None => (false, rest),
    };
    rest.strip_prefix('>')?;
    let used = text.len() - rest.len() + 1;
    Some((name, attrs, self_closing, used))
}

fn skip_element(html: &str, index: usize, tag: &str) -> usize {
    let lower = html[index..].to_ascii_lowercase();
    let needle = format!("</{tag}");
    let mut from = 0;
    while let Some(found) = lower[from..].find(&needle) {
        let start = from + found;
        let after = lower[start + needle.len()..].trim_start();
        if after.starts_with('>') {
            return index + lower.len() - after.len() + 1;
        }
        from = start + needle.len();
    }
    html.len()
}

fn is_allowed_tag(tag: &str) -> bool {
    HTML_TAGS.binary_search(&tag).is_ok()
        || tag == "svg"
        || SVG_SHAPES.contains(&tag)
        || MATH_TAGS.binary_search(&tag).is_ok()
}

pub(crate) fn sanitize_html(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut open: Vec<(String, bool)> = Vec::new();
    let mut index = 0;
    while index < html.len() {
        let Some(lt) = html[index..].find('<').map(|offset| index + offset) else {
            out.push_str(&html[index..]);
            break;
        };
        out.push_str(&html[index..lt]);
        index = lt;
        let rest = &html[index..];
        if let Some(comment) = rest.strip_prefix("<!--") {
            index = comment
                .find("-->")
                .map_or(html.len(), |end| index + 4 + end + 3);
            continue;
        }
        if rest[1..].starts_with(['!', '?']) {
            index = rest.find('>').map_or(html.len(), |end| index + end + 1);
            continue;
        }
        if let Some((tag, used)) = match_close_tag(rest) {
            index += used;
            if let Some(position) = open.iter().rposition(|(name, _)| *name == tag) {
                while open.len() > position {
                    let (name, _) = open.pop().expect("open element");
                    let _ = write!(out, "</{name}>");
                }
            }
            continue;
        }
        let Some((tag, attrs, self_closing, used)) = match_open_tag(rest) else {
            out.push_str("&lt;");
            index += 1;
            continue;
        };
        index += used;
        if DROP_WITH_CONTENT.contains(&tag.as_str()) {
            if tag == "plaintext" {
                index = html.len();
            } else if !self_closing {
                index = skip_element(html, index, &tag);
            }
            continue;
        }
        if !is_allowed_tag(&tag) {
            continue;
        }
        let in_katex = open.last().is_some_and(|(_, katex)| *katex);
        let mark = out.len();
        out.push('<');
        out.push_str(&tag);
        let cleaned = clean_attrs(&tag, &attrs, in_katex, &mut out);
        if cleaned.drop {
            out.truncate(mark);
            if !self_closing {
                index = skip_element(html, index, &tag);
            }
            continue;
        }
        if SVG_SHAPES.contains(&tag.as_str()) {
            out.push_str("/>");
        } else if HTML_VOID.contains(&tag.as_str()) {
            out.push('>');
        } else if self_closing {
            out.push_str("></");
            out.push_str(&tag);
            out.push('>');
        } else {
            out.push('>');
            open.push((tag, cleaned.katex));
        }
    }
    while let Some((name, _)) = open.pop() {
        let _ = write!(out, "</{name}>");
    }
    out
}

pub(crate) fn escape_attr(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    for (index, ch) in value.char_indices() {
        match ch {
            '&' if is_entity_reference(&value[index + 1..]) => output.push('&'),
            _ => push_escaped(&mut output, ch),
        }
    }
    output
}

fn is_entity_reference(after: &str) -> bool {
    let name = after.strip_prefix('#').unwrap_or(after);
    let len = name
        .find(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'))
        .unwrap_or(name.len());
    len > 0 && name[len..].starts_with(';')
}

fn push_escaped(output: &mut String, ch: char) {
    match ch {
        '&' => output.push_str("&amp;"),
        '<' => output.push_str("&lt;"),
        '>' => output.push_str("&gt;"),
        '"' => output.push_str("&quot;"),
        '\'' => output.push_str("&#39;"),
        _ => output.push(ch),
    }
}

pub(crate) fn escape_html(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    for ch in value.chars() {
        push_escaped(&mut output, ch);
    }
    output
}

pub(crate) fn find_attr_value_start(tag: &str, name: &str) -> Option<usize> {
    let mut needle = String::with_capacity(name.len() + 2);
    needle.push_str(name);
    needle.push_str("=\"");
    let nlen = needle.len();
    let mut in_dq = false;
    let mut in_sq = false;
    let mut i = 0;
    while i + nlen <= tag.len() {
        let c = tag[i..].chars().next()?;
        match c {
            '"' if !in_sq => {
                in_dq = !in_dq;
                i += 1;
                continue;
            }
            '\'' if !in_dq => {
                in_sq = !in_sq;
                i += 1;
                continue;
            }
            _ => {}
        }
        let starts_attribute = i > 0 && tag.as_bytes()[i - 1].is_ascii_whitespace();
        if starts_attribute && !in_dq && !in_sq && tag[i..].starts_with(needle.as_str()) {
            return Some(i + nlen);
        }
        i += c.len_utf8();
    }
    None
}

pub(crate) fn has_attribute(tag: &str, name: &str) -> bool {
    let mut in_dq = false;
    let mut in_sq = false;
    let mut i = 0;
    while let Some(c) = tag[i..].chars().next() {
        match c {
            '"' if !in_sq => in_dq = !in_dq,
            '\'' if !in_dq => in_sq = !in_sq,
            _ => {}
        }
        if !in_dq
            && !in_sq
            && i > 0
            && tag.as_bytes()[i - 1].is_ascii_whitespace()
            && tag[i..]
                .get(..name.len())
                .is_some_and(|candidate| candidate.eq_ignore_ascii_case(name))
        {
            let end = i + name.len();
            if tag.as_bytes().get(end).is_some_and(|byte| {
                byte.is_ascii_whitespace() || matches!(byte, b'=' | b'>' | b'/')
            }) {
                return true;
            }
        }
        i += c.len_utf8();
    }
    false
}

pub(crate) fn tag_close_offset(tag: &str) -> Option<usize> {
    let mut chars = tag.char_indices().peekable();
    while let Some((i, ch)) = chars.next() {
        match ch {
            '>' => return Some(i),
            '"' | '\'' => {
                let quote = ch;
                for (_, c) in chars.by_ref() {
                    if c == quote {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    #[test]
    fn keeps_searched_allowlists_sorted() {
        for list in [
            super::HTML_TAGS,
            super::MATH_TAGS,
            super::SVG_ATTRS,
            super::MATH_ATTRS,
        ] {
            assert!(list.is_sorted(), "{list:?}");
        }
    }

    use super::*;

    #[test]
    fn removes_unsafe_urls() {
        let html = sanitize_html(r#"<a href="javascript:alert(1)">link</a>"#);
        assert!(!html.contains("javascript:"));
        assert!(html.contains("link"));
    }

    #[test]
    fn removes_script_content_event_handlers_and_encoded_unsafe_urls() {
        let html = sanitize_html(
            r#"<script>alert(1)</script><img src="x" onerror="alert(2)"><a href="java&#x73;cript:alert(3)" onclick="alert(4)">link</a>"#,
        );
        assert!(!html.contains("alert("));
        assert!(!html.contains("onerror"));
        assert!(!html.contains("onclick"));
        assert!(!html.contains("javascript:"));
        assert!(html.contains("link"));
    }

    #[test]
    fn restricts_classes_to_known_engine_namespaces() {
        let html =
            sanitize_html(r#"<div class="mdrs-tabs arbitrary"><p class="fixed">text</p></div>"#);
        assert!(html.contains("class=\"mdrs-tabs\""));
        assert!(!html.contains("arbitrary"));
        assert!(!html.contains("fixed"));
    }

    #[test]
    fn does_not_truncate_tag_at_gt_inside_attribute_value() {
        let html = sanitize_html(r#"<div title="a>b" class="mdrs-alert arbitrary">text</div>"#);
        assert!(html.contains("class=\"mdrs-alert\""));
        assert!(!html.contains("arbitrary"));
        assert!(html.contains("text"));
    }

    #[test]
    fn removes_empty_class_attribute() {
        assert_eq!(
            sanitize_html(r#"<div class="arbitrary">text</div>"#),
            "<div>text</div>"
        );
    }

    #[test]
    fn escapes_every_special_character() {
        assert_eq!(escape_html("&<>\"'x"), "&amp;&lt;&gt;&quot;&#39;x");
    }

    #[test]
    fn escapes_stray_angle_brackets_and_closes_open_elements() {
        assert_eq!(sanitize_html("a < b"), "a &lt; b");
        assert_eq!(sanitize_html("<div><p>x"), "<div><p>x</p></div>");
    }

    #[test]
    fn finds_attributes_outside_quoted_values() {
        assert!(has_attribute("<p hidden>", "hidden"));
        assert!(has_attribute("<p title='a' HIDDEN=\"\">", "hidden"));
        assert!(!has_attribute("<p title='a hidden'>", "hidden"));
        assert!(!has_attribute("<p hidden-x>", "hidden"));
        assert!(!has_attribute("<p title=\"it's\" data-hidden>", "hidden"));
        assert_eq!(
            find_attr_value_start("<a 'x' href=\"y\">", "href"),
            Some(13)
        );
        assert_eq!(
            find_attr_value_start("<a title='href=\"y\"'>", "href"),
            None
        );
        assert_eq!(tag_close_offset("<a title=\"x>"), None);
    }

    #[test]
    fn drops_unknown_classes_without_a_double_space() {
        let html = sanitize_html(r#"<div class="arbitrary" title="t">text</div>"#);
        assert!(!html.contains("class="));
        assert!(!html.contains("  "));
    }

    #[test]
    fn survives_unterminated_tags_and_bare_angle_brackets() {
        for input in ["a <div class=\"mdrs", "<div class=\"mdrs", "a < b"] {
            let html = sanitize_html(input);
            assert!(!html.contains("<div"), "{input:?} -> {html:?}");
        }
    }

    #[test]
    fn sanitizes_like_the_typescript_allowlist() {
        for (input, expected) in [
            (
                r#"<iframe src="https://www.youtube.com/embed/abc_1" loading="lazy" allowfullscreen></iframe>"#,
                r#"<iframe src="https://www.youtube.com/embed/abc_1" loading="lazy" allowfullscreen></iframe>"#,
            ),
            (
                r#"<iframe src="https://codepen.io/u-1/embed/pen?default-tab=result"></iframe>"#,
                r#"<iframe src="https://codepen.io/u-1/embed/pen?default-tab=result"></iframe>"#,
            ),
            (
                r#"<iframe src="https://evil.example/embed/x"><b>x</b></iframe>after"#,
                r#"after"#,
            ),
            (r#"<iframe title="t"></iframe>after"#, r#"after"#),
            (r#"<iframe src="https://evil.example"/>after"#, r#"after"#),
            (
                r#"<button onclick="x" type="submit">b</button><ol start="3"><li>i</li></ol>"#,
                r#"<button type="button">b</button><ol start="3"><li>i</li></ol>"#,
            ),
            (
                r#"<table><tr><td align=left colspan=2>c</td><th rowspan='2'>h</th></tr></table>"#,
                r#"<table><tr><td align="left" colspan="2">c</td><th rowspan="2">h</th></tr></table>"#,
            ),
            (
                r#"<details open><summary>s</summary>d</details>"#,
                r#"<details open><summary>s</summary>d</details>"#,
            ),
            (
                r#"<span style="color: red; position: fixed">s</span><span style="position: relative">r</span><span style="nocolon">n</span>"#,
                r#"<span>s</span><span style="position: relative">r</span><span>n</span>"#,
            ),
            (
                r#"<div id="mdrs-ok.1" role="note">a</div><div id="bad" role="No Way">b</div>"#,
                r#"<div id="mdrs-ok.1" role="note">a</div><div>b</div>"#,
            ),
            (
                r#"<div class="katex katex-html hljs-keyword bi bi-github fixed absolute z-10 top-0 -inset-x-2 left-auto mdrs-x foo">c</div>"#,
                r#"<div class="katex katex-html hljs-keyword bi bi-github mdrs-x foo">c</div>"#,
            ),
            ("<a href=\"java\u{e000}script:x\">l</a>", r#"<a>l</a>"#),
            (r#"<!-- c --><!doctype html><?xml x?>t"#, r#"t"#),
            (
                r#"<script>alert(1)</script><style>p{}</style><plaintext>rest"#,
                r#""#,
            ),
            (
                r#"<svg viewBox="0 0 1 1"><path d="M0"/><circle cx="1" cy="1" r="1"></circle></svg><br/><span/>x"#,
                r#"<svg viewBox="0 0 1 1"><path d="M0"/><circle cx="1" cy="1" r="1"/></svg><br><span></span>x"#,
            ),
            (r#"</>x</ p>y"#, r#"&lt;/>x&lt;/ p>y"#),
            (
                r#"<div><script>a<script>b</script>c</script></div>d"#,
                r#"<div>c</div>d"#,
            ),
            (
                r#"<p title=x=y data-x=`y`>p</p><p title=>q</p>"#,
                r#"&lt;p title=x=y data-x=`y`>p&lt;p title=>q"#,
            ),
            (
                r#"<a href="&#106;avascript:x">a</a><a href="&#x6A;avascript:x">b</a>"#,
                r#"<a>a</a><a>b</a>"#,
            ),
            (
                r#"<span title="a &amp; &#x41; &#65; &AMP; &bogus; & &#x1234567; &#12345678; &; &1x; &#xZZ; &#;">t</span>"#,
                r#"<span title="a &amp; A A &amp; &amp;bogus; &amp; &amp;#x1234567; &amp;#12345678; &amp;; &amp;1x; &amp;#xZZ; &amp;#;">t</span>"#,
            ),
            (
                r#"<div class="mdrs hljs katex- language-c++ bi- mdrs-x- mdrs-ok">c</div>"#,
                r#"<div class="mdrs hljs language-c++ mdrs-ok">c</div>"#,
            ),
            (
                r#"<img src="javascript:x" alt="a"><img alt= src="https://e.example/a.png">"#,
                r#"<img alt="a">&lt;img alt= src="https://e.example/a.png">"#,
            ),
            (
                "<script>a</scriptx>b</script >c<script/>d<style>p</style >e",
                "cde",
            ),
            (
                r#"<img src="mailto:a@b.c" alt="m"><i class="bi-github bi-Bad">i</i>"#,
                r#"<img alt="m"><i class="bi-github">i</i>"#,
            ),
            ("<style>a</stylex>b</style>c<script>never closed", "c"),
        ] {
            assert_eq!(sanitize_html(input), expected, "{input}");
        }
    }

    #[test]
    fn checks_katex_and_hljs_class_suffixes() {
        assert!(class_token_allowed("hljs-keyword"));
        assert!(class_token_allowed("katex-html"));
        assert!(!class_token_allowed("katex-a!b"));
    }
}
