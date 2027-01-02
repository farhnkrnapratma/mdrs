use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt::Write as _;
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
/// Elements pelers diagrams use besides the shapes; allowed only inside an open `<svg>`.
const SVG_CONTAINERS: &[&str] = &[
    "defs",
    "desc",
    "g",
    "image",
    "lineargradient",
    "stop",
    "text",
    "title",
    "tspan",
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
    "aria-labelledby",
    "aria-roledescription",
    "cx",
    "cy",
    "d",
    "data-icon",
    "data-id",
    "fill",
    "fill-opacity",
    "font-family",
    "font-size",
    "font-style",
    "font-weight",
    "gradientunits",
    "height",
    "offset",
    "opacity",
    "points",
    "preserveaspectratio",
    "r",
    "rx",
    "ry",
    "stop-color",
    "stroke",
    "stroke-dasharray",
    "stroke-linecap",
    "stroke-linejoin",
    "stroke-width",
    "style",
    "text-anchor",
    "transform",
    "viewbox",
    "width",
    "x",
    "x1",
    "x2",
    "xml:space",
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
        "image" => &["href"],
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
    while let Some((before, after)) = rest.split_once('&') {
        out.push_str(before);
        match decode_entity(after) {
            Some((ch, tail)) => {
                out.push(ch);
                rest = tail;
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    Cow::Owned(out)
}

/// The character a `&name;` reference stands for, given the text after `&`, with the text
/// after its `;`.
fn decode_entity(body: &str) -> Option<(char, &str)> {
    let (name, used) = body.split_once(';')?;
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
    let value = href.trim_matches(crate::define::is_js_space);
    if value.contains(['\u{e000}', '\u{e001}']) {
        return None;
    }
    crate::kernel::url::url_scheme_allowed(decode_entities(value).as_bytes()).then_some(value)
}

fn push_attr(out: &mut String, name: &str, value: &str) {
    out.reserve(name.len() + value.len() + 4);
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    let mut rest = value;
    while let Some((at, ch)) = rest
        .char_indices()
        .find(|&(_, ch)| matches!(ch, '&' | '<' | '>' | '"' | '\''))
    {
        let (text, tail) = rest.split_at_checked(at).unwrap_or((rest, ""));
        out.push_str(text);
        push_escaped(out, ch);
        rest = tail.get(1..).unwrap_or_default();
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

/// Space-separated lowercase tokens, as in `role="graphics-document document"`.
fn is_token_list(value: &str) -> bool {
    value.split(' ').all(|token| {
        !token.is_empty()
            && token
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte == b'-')
    })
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

/// Every `url(…)` in the value points at an element of the document (`#mdrs-…`).
fn local_references_only(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower.match_indices("url(").all(|(start, _)| {
        lower
            .get(start + 4..)
            .and_then(|tail| tail.split_once(')'))
            .and_then(|(target, _)| target.strip_prefix('#'))
            .is_some_and(id_allowed)
    })
}

/// A declaration pelers puts on its SVG: custom properties and a few presentation properties,
/// with plain values and `var()` only.
fn svg_style_declaration_allowed(part: &str) -> bool {
    let Some((property, value)) = part.split_once(':') else {
        return false;
    };
    let custom = |prefix: &str| {
        property.strip_prefix(prefix).is_some_and(|rest| {
            !rest.is_empty()
                && rest
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        })
    };
    let property_ok = custom("--_")
        || custom("--pelers-")
        || matches!(
            property,
            "color"
                | "direction"
                | "fill"
                | "fill-opacity"
                | "font"
                | "font-family"
                | "font-style"
                | "font-weight"
                | "height"
                | "letter-spacing"
                | "max-width"
                | "opacity"
                | "rx"
                | "stroke"
                | "stroke-dasharray"
                | "stroke-dashoffset"
                | "stroke-width"
                | "text-transform"
                | "word-spacing"
        );
    let lower = value.to_ascii_lowercase();
    property_ok
        && !value.is_empty()
        && !lower.contains("url(")
        && !lower.contains("expression")
        && value
            .chars()
            .all(|ch| is_word(ch) || ch == ' ' || "-+.#%(),".contains(ch))
}

fn safe_svg_style(value: &str) -> String {
    let declarations: Vec<&str> = value.split(';').filter(|part| !part.is_empty()).collect();
    if declarations
        .iter()
        .all(|part| svg_style_declaration_allowed(part))
    {
        declarations.join(";")
    } else {
        String::new()
    }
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
    if is_svg_tag(tag) {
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
        rest = rest.trim_start_matches(|ch| !is_name_char(ch));
        if rest.is_empty() {
            return attrs;
        }
        let name_end = rest.find(|ch| !is_name_char(ch)).unwrap_or(rest.len());
        let (name, tail) = rest.split_at_checked(name_end).unwrap_or((rest, ""));
        rest = tail;
        let after_space = rest.trim_start();
        let mut value = None;
        if let Some(after_eq) = after_space.strip_prefix('=') {
            let after_eq = after_eq.trim_start();
            let quoted = |quote: char| {
                after_eq
                    .strip_prefix(quote)
                    .and_then(|inner| inner.split_once(quote))
            };
            if let Some((inner, tail)) = quoted('"').or_else(|| quoted('\'')) {
                value = Some(inner);
                rest = tail;
            } else {
                let end = after_eq
                    .find(|ch: char| ch.is_whitespace() || "\"'=<>`".contains(ch))
                    .unwrap_or(after_eq.len());
                let (unquoted, tail) = after_eq.split_at_checked(end).unwrap_or((after_eq, ""));
                value = Some(unquoted);
                rest = tail;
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
    let opens_new_tab = parse_attrs(source).iter().any(|(name, value)| {
        name.eq_ignore_ascii_case("target")
            && value.is_some_and(|value| decode_entities(value) == "_blank")
    });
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
            if (tag == "image" || (name == "src" && tag != "iframe")) && !is_media_url(url) {
                continue;
            }
            if tag == "iframe" && !embed_src_allowed(url) {
                return Cleaned { drop: true, katex };
            }
            push_attr(out, &name, url);
        } else if name == "class" {
            katex = katex || is_katex_root(&raw);
            // Diagram classes (`pelers-*`, Mermaid `classDef` names) follow the KaTeX rule.
            let value = safe_class(&raw, katex || is_svg_tag(tag));
            if !value.is_empty() {
                push_attr(out, "class", &value);
            }
        } else if name == "style" {
            let value = if is_svg_tag(tag) {
                safe_svg_style(&raw)
            } else {
                safe_style(&raw)
            };
            if !value.is_empty() {
                push_attr(out, "style", &value);
            }
        } else if name == "id" {
            if id_allowed(&raw) {
                push_attr(out, "id", &raw);
            }
        } else if name == "target" {
        } else if name == "rel" {
            // `target="_blank"` links get `rel="noopener noreferrer"` below instead.
            if !opens_new_tab
                && is_token_list(&raw)
                && raw
                    .split(' ')
                    .all(|token| matches!(token, "noopener" | "noreferrer" | "nofollow" | "ugc"))
            {
                push_attr(out, "rel", &raw);
            }
        } else if name == "type" && tag == "button" {
            out.push_str(" type=\"button\"");
        } else if name == "role" {
            if is_token_list(&raw) {
                push_attr(out, "role", &raw);
            }
        } else if is_svg_tag(tag) && !local_references_only(&raw) {
        } else {
            push_attr(out, svg_case(&name), &raw);
        }
    }
    if tag == "a" && opens_new_tab {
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
    let (name, after) = body.split_at_checked(len)?;
    let after = after.trim_start();
    after.strip_prefix('>')?;
    Some((name.to_ascii_lowercase(), text.len() - after.len() + 1))
}

fn match_open_tag(text: &str) -> Option<(String, String, bool, usize)> {
    let body = text.strip_prefix('<')?;
    let len = tag_name_len(body);
    if len == 0 {
        return None;
    }
    let (name, mut rest) = body.split_at_checked(len)?;
    let name = name.to_ascii_lowercase();
    let attrs_start = rest;
    loop {
        let trimmed = rest.trim_start();
        if trimmed.len() == rest.len() || trimmed.is_empty() || !trimmed.starts_with(is_name_char) {
            break;
        }
        let name_end = trimmed
            .find(|ch| !is_name_char(ch))
            .unwrap_or(trimmed.len());
        let mut after = trimmed.get(name_end..)?;
        let spaced = after.trim_start();
        if let Some(after_eq) = spaced.strip_prefix('=') {
            let after_eq = after_eq.trim_start();
            if let Some(quote) = after_eq
                .chars()
                .next()
                .filter(|ch| *ch == '"' || *ch == '\'')
            {
                after = after_eq.get(1..)?.split_once(quote)?.1;
            } else {
                let end = after_eq
                    .find(|ch: char| ch.is_whitespace() || "\"'=<>`".contains(ch))
                    .unwrap_or(after_eq.len());
                if end == 0 {
                    return None;
                }
                after = after_eq.get(end..)?;
            }
        }
        rest = after;
    }
    let attrs = attrs_start.strip_suffix(rest)?.to_owned();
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
    let lower = html.get(index..).unwrap_or_default().to_ascii_lowercase();
    let needle = format!("</{tag}");
    let mut from = 0;
    while let Some(found) = lower.get(from..).and_then(|tail| tail.find(&needle)) {
        let start = from + found;
        let after = lower
            .get(start + needle.len()..)
            .unwrap_or_default()
            .trim_start();
        if after.starts_with('>') {
            return index + lower.len() - after.len() + 1;
        }
        from = start + needle.len();
    }
    html.len()
}

fn is_svg_tag(tag: &str) -> bool {
    tag == "svg" || SVG_SHAPES.contains(&tag) || SVG_CONTAINERS.contains(&tag)
}

fn is_allowed_tag(tag: &str, in_svg: bool) -> bool {
    HTML_TAGS.binary_search(&tag).is_ok()
        || tag == "svg"
        || SVG_SHAPES.contains(&tag)
        || (in_svg && SVG_CONTAINERS.contains(&tag))
        || MATH_TAGS.binary_search(&tag).is_ok()
}

/// The SVG spelling of a lowercased element or attribute name.
fn svg_case(name: &str) -> &str {
    match name {
        "viewbox" => "viewBox",
        "preserveaspectratio" => "preserveAspectRatio",
        "lineargradient" => "linearGradient",
        "gradientunits" => "gradientUnits",
        other => other,
    }
}

pub(crate) fn sanitize_html(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut open: Vec<(String, bool)> = Vec::new();
    // Open elements per name, so nesting checks and unmatched closing tags skip the stack scan.
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut index = 0;
    while index < html.len() {
        // `index` always sits on a character boundary, so `get` never falls back.
        let tail = html.get(index..).unwrap_or_default();
        let Some(lt) = tail.find('<') else {
            out.push_str(tail);
            break;
        };
        let (text, rest) = tail.split_at_checked(lt).unwrap_or((tail, ""));
        out.push_str(text);
        index += lt;
        if let Some(comment) = rest.strip_prefix("<!--") {
            index = comment
                .find("-->")
                .map_or(html.len(), |end| index + 4 + end + 3);
            continue;
        }
        if rest.starts_with("<!") || rest.starts_with("<?") {
            index = rest.find('>').map_or(html.len(), |end| index + end + 1);
            continue;
        }
        if let Some((tag, used)) = match_close_tag(rest) {
            index += used;
            let counted = counts.get(&tag).is_some_and(|&count| count > 0);
            // Check the count first, so a stray close tag never scans the open elements.
            let position = counted
                .then(|| open.iter().rposition(|(name, _)| *name == tag))
                .flatten();
            if let Some(position) = position {
                for (name, _) in open.drain(position..).rev() {
                    if let Some(count) = counts.get_mut(&name) {
                        *count -= 1;
                    }
                    let _ = write!(out, "</{}>", svg_case(&name));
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
        let in_svg = counts.get("svg").is_some_and(|&count| count > 0);
        if DROP_WITH_CONTENT.contains(&tag.as_str()) && !(in_svg && tag == "title") {
            if tag == "plaintext" {
                index = html.len();
            } else if !self_closing {
                index = skip_element(html, index, &tag);
            }
            continue;
        }
        if !is_allowed_tag(&tag, in_svg) {
            continue;
        }
        let in_katex = open.last().is_some_and(|(_, katex)| *katex);
        let mark = out.len();
        out.push('<');
        out.push_str(svg_case(&tag));
        let cleaned = clean_attrs(&tag, &attrs, in_katex, &mut out);
        if cleaned.drop {
            out.truncate(mark);
            if !self_closing {
                index = skip_element(html, index, &tag);
            }
            continue;
        }
        if SVG_SHAPES.contains(&tag.as_str()) || matches!(tag.as_str(), "stop" | "image") {
            out.push_str("/>");
        } else if HTML_VOID.contains(&tag.as_str()) {
            out.push('>');
        } else if self_closing {
            out.push_str("></");
            out.push_str(svg_case(&tag));
            out.push('>');
        } else {
            out.push('>');
            *counts.entry(tag.clone()).or_default() += 1;
            open.push((tag, cleaned.katex));
        }
    }
    while let Some((name, _)) = open.pop() {
        let _ = write!(out, "</{}>", svg_case(&name));
    }
    out
}

pub(crate) fn escape_attr(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    for (index, ch) in value.char_indices() {
        match ch {
            '&' if value.get(index + 1..).is_some_and(is_entity_reference) => output.push('&'),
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
    len > 0 && name.get(len..).is_some_and(|tail| tail.starts_with(';'))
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
    fn sanitizes_to_the_allowlist() {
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

    #[test]
    fn keeps_diagram_svg_unchanged() {
        let svg = concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" class="pelers pelers-gitGraph" role="graphics-document document" aria-roledescription="flowchart" viewBox="0 0 2 2" style="max-width:100%;--_bg:var(--pelers-bg,#fff);font-family:var(--pelers-font,sans-serif)">"#,
            r#"<title id="mdrs-diagram-1-title">T</title><desc id="mdrs-diagram-1-desc">D</desc>"#,
            r##"<defs><linearGradient id="mdrs-diagram-1-g" gradientUnits="userSpaceOnUse" x1="0" x2="1"><stop offset="0" stop-color="#fff"/></linearGradient></defs>"##,
            r#"<g class="pelers-node urgent" data-id="A&amp;&#39;s" transform="translate(1,2)" font-size="12"><rect width="1" height="1" style="rx:var(--_r);fill:#f96"/>"#,
            r#"<path d="M0" fill="url(#mdrs-diagram-1-g)" stroke-dasharray="5 5"/><text x="1" y="2" text-anchor="middle" xml:space="preserve"><tspan x="1" font-weight="bold">a</tspan></text>"#,
            r#"<image href="https://example.com/i.png" x="0" y="0" width="1" height="1" preserveAspectRatio="none"/><a href="https://x.test" rel="noopener">l</a></g></svg>"#,
        );
        assert_eq!(sanitize_html(svg), svg);
    }

    #[test]
    fn strips_unsafe_diagram_markup() {
        for (input, expected) in [
            (
                r#"<svg><g class="fixed z-10 ok" fill="url(https://x.test/a)" style="fill:url(#mdrs-a)"><text style="width:expression(1)">t</text></g></svg>"#,
                r#"<svg><g class="ok"><text>t</text></g></svg>"#,
            ),
            (
                r#"<svg><g stroke="url(#evil)" style="--_A:1"/><g fill="url(#mdrs-a" style="fill:red!important"/><g style="nocolon"/><g style="fill:"/></svg>"#,
                "<svg><g></g><g></g><g></g><g></g></svg>",
            ),
            (
                r#"<svg><image href="javascript:alert(1)"/><image href="data:image/png;base64,x"/><title>t</title></svg>"#,
                "<svg><image/><image/><title>t</title></svg>",
            ),
            ("<g>x</g><text>y</text><title>t</title>z", "xyz"),
            (
                r#"<span style="fill:red" class="pelers-x">s</span>"#,
                "<span>s</span>",
            ),
            (
                r#"<a href="https://x.test" target="_blank" rel="nofollow">a</a><a href="https://x.test" rel="opener">b</a><a href="https://x.test" rel="nofollow  ugc">c</a><a href="https://x.test" rel="nofollow ugc">d</a>"#,
                r#"<a href="https://x.test" target="_blank" rel="noopener noreferrer">a</a><a href="https://x.test">b</a><a href="https://x.test">c</a><a href="https://x.test" rel="nofollow ugc">d</a>"#,
            ),
            (
                r#"<p role="Graphics">r</p><p role="note">n</p>"#,
                r#"<p>r</p><p role="note">n</p>"#,
            ),
        ] {
            assert_eq!(sanitize_html(input), expected, "{input}");
        }
    }
    // Emoji, CJK and combining marks around every place the sanitizer slices its input:
    // text runs, tags, comments, attributes, entities, `url(…)` and truncated markup.
    #[test]
    fn keeps_multibyte_characters_whole() {
        let html: &[(&str, &str)] = &[
            ("", ""),
            ("中文 < 👍 <b>e\u{301}</b>", "中文 &lt; 👍 <b>e\u{301}</b>"),
            (
                "<div title=\"中👍\" data-x=e\u{301}>文</div>",
                "<div title=\"中👍\">文</div>",
            ),
            (
                "<p title='中文'>x</p><p title=中文>y</p>",
                "<p title=\"中文\">x</p><p title=\"中文\">y</p>",
            ),
            ("<!-- 注释 👍 -->中<!doctype 文><?xml 👍?>末", "中末"),
            (
                "<script>中文 </SCRIPT ></script>👍<style>👍</style >中",
                "👍中",
            ),
            (
                "<span>中</span 文>👍</span>",
                "<span>中&lt;/span 文>👍</span>",
            ),
            (
                "<svg><rect fill=\"url(#mdrs-中)\" stroke=\"url(#evil👍)\"/></svg>",
                "<svg><rect/></svg>",
            ),
            (
                "<a title=\"&中; &amp;文 &#x1F44D; &👍\">x</a>",
                "<a title=\"&amp;中; &amp;文 👍 &amp;👍\">x</a>",
            ),
            (
                "<a href=\"ja&#118;ascript:中\">x</a><a href=\"https://例え.jp/👍\">y</a>",
                "<a>x</a><a href=\"https://例え.jp/👍\">y</a>",
            ),
            (
                "<b title=\"中&\">x</b><div 中文=x>y</div>",
                "<b title=\"中&amp;\">x</b><div>y</div>",
            ),
            ("<div title=\"中", "&lt;div title=\"中"),
            ("<中", "&lt;中"),
            ("</中", "&lt;/中"),
            ("<a b=", "&lt;a b="),
            ("<a b='👍", "&lt;a b='👍"),
            ("👍<", "👍&lt;"),
            ("<!--👍", ""),
            ("<!👍", ""),
            ("<script>👍", ""),
        ];
        for (input, expected) in html {
            assert_eq!(sanitize_html(input), *expected, "{input:?}");
        }
        let text: &[(&str, &str, &str)] = &[
            ("", "", ""),
            ("&", "&amp;", "&"),
            (
                "中&amp;文&👍;&#x4E2D;&e\u{301}&",
                "中&amp;文&amp;👍;&#x4E2D;&amp;e\u{301}&amp;",
                "中&文&👍;中&e\u{301}&",
            ),
            (
                "&中;&#20013;&#x;&#;&;👍&amp",
                "&amp;中;&#20013;&#x;&amp;#;&amp;;👍&amp;amp",
                "&中;中&#x;&#;&;👍&amp",
            ),
        ];
        for (input, attr, decoded) in text {
            assert_eq!(escape_attr(input), *attr, "{input:?}");
            assert_eq!(decode_entities(input), *decoded, "{input:?}");
        }
    }
}
