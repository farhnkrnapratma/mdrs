use std::collections::HashMap;
use std::sync::OnceLock;

use regex::Regex;
use serde_json::{Map, Number, Value};
use yaml_rust2::parser::{MarkedEventReceiver, Parser, Tag};
use yaml_rust2::scanner::{Marker, TScalarStyle};
use yaml_rust2::{Event, ScanError};

const MAX_DEPTH: usize = 16;

/// A document's leading YAML frontmatter, split from the Markdown body.
#[derive(Clone, Debug, PartialEq)]
pub struct Frontmatter<'a> {
    /// The parsed mapping, or `None` when there is no frontmatter or it is invalid.
    pub data: Option<Map<String, Value>>,
    /// The Markdown after the frontmatter; the whole document when there is none or it is invalid.
    pub body: &'a str,
    /// Why the frontmatter could not be used, when it is present but invalid.
    pub error: Option<String>,
}

/// The post fields read from an imported document's frontmatter.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportedPost {
    /// The `title` field, trimmed, when it is a string.
    pub title: Option<String>,
    /// The `excerpt` field, trimmed, when it is a string.
    pub excerpt: Option<String>,
    /// The `tags` field as a list or a comma-separated string.
    pub tags: Option<Vec<String>>,
    /// The Markdown body without the frontmatter and leading blank lines.
    pub body: String,
    /// Frontmatter keys other than `title`, `excerpt` and `tags`.
    pub ignored: Vec<String>,
    /// Why the frontmatter could not be used, when it is invalid.
    pub error: Option<String>,
}

#[expect(
    clippy::expect_used,
    reason = "a constant pattern; every frontmatter test compiles it"
)]
fn frontmatter_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^\x{FEFF}?---[ \t]*\r?\n((?s:.)*?)\r?\n(?:---|\.\.\.)[ \t]*(?:\r?\n|$)")
            .expect("frontmatter pattern")
    })
}

/// Splits leading YAML frontmatter from a document.
#[must_use]
pub fn extract_frontmatter(markdown: &str) -> Frontmatter<'_> {
    let Some(found) = frontmatter_re().captures(markdown) else {
        return Frontmatter {
            data: None,
            body: markdown,
            error: None,
        };
    };
    let end = found.get(0).map_or(0, |whole| whole.end());
    let yaml = found.get(1).map_or("", |inner| inner.as_str());
    let parsed = if yaml.trim_matches(crate::define::is_js_space).is_empty() {
        Ok(Value::Object(Map::new()))
    } else {
        parse(yaml)
    };
    let invalid = |error: String| Frontmatter {
        data: None,
        body: markdown,
        error: Some(error),
    };
    match parsed {
        Ok(Value::Object(data)) => Frontmatter {
            data: Some(data),
            body: &markdown[end..],
            error: None,
        },
        Ok(_) => invalid("Frontmatter must be a YAML mapping of keys to values.".to_owned()),
        Err(reason) => invalid(format!("Frontmatter is not valid YAML: {reason}")),
    }
}

/// Reads the post fields of an imported document.
#[must_use]
pub fn import_post_document(text: &str) -> ImportedPost {
    let Frontmatter { data, body, error } = extract_frontmatter(text);
    let Some(data) = data else {
        return ImportedPost {
            body: text.to_owned(),
            error,
            ..ImportedPost::default()
        };
    };
    let string = |key: &str| {
        data.get(key)
            .and_then(Value::as_str)
            .map(|value| value.trim_matches(crate::define::is_js_space).to_owned())
    };
    let mut rest = body;
    while let Some(line_end) = rest.find('\n') {
        let line = rest[..line_end]
            .strip_suffix('\r')
            .unwrap_or(&rest[..line_end]);
        if !line.bytes().all(|byte| byte == b' ' || byte == b'\t') {
            break;
        }
        rest = &rest[line_end + 1..];
    }
    ImportedPost {
        title: string("title"),
        excerpt: string("excerpt"),
        tags: data.get("tags").and_then(read_tags),
        body: rest.to_owned(),
        ignored: data
            .keys()
            .filter(|key| !matches!(key.as_str(), "title" | "excerpt" | "tags"))
            .cloned()
            .collect(),
        error: None,
    }
}

fn read_tags(value: &Value) -> Option<Vec<String>> {
    let items: Vec<String> = match value {
        Value::Array(items) => items
            .iter()
            .filter_map(|item| match item {
                Value::String(text) => Some(text.clone()),
                Value::Number(number) => Some(js_string(number)),
                _ => None,
            })
            .collect(),
        Value::String(text) => text.split(',').map(str::to_owned).collect(),
        _ => return None,
    };
    Some(
        items
            .iter()
            .map(|item| item.trim_matches(crate::define::is_js_space).to_owned())
            .filter(|item| !item.is_empty())
            .collect(),
    )
}

fn js_string(number: &Number) -> String {
    number.as_i64().map_or_else(
        || crate::define::js_number(number.as_f64().unwrap_or(f64::NAN)),
        |int| int.to_string(),
    )
}

enum Frame {
    Seq(Vec<Value>, usize),
    Map(Map<String, Value>, Option<String>, usize),
}

impl Frame {
    fn into_value(self) -> (Value, usize) {
        match self {
            Self::Seq(items, anchor) => (Value::Array(items), anchor),
            Self::Map(map, _, anchor) => (Value::Object(map), anchor),
        }
    }
}

#[derive(Default)]
struct Builder {
    stack: Vec<Frame>,
    anchors: HashMap<usize, Value>,
    documents: usize,
    root: Option<Value>,
    error: Option<String>,
}

fn at(message: &str, mark: Marker) -> String {
    format!("{message} ({}:{})", mark.line(), mark.col() + 1)
}

/// `^[-+]?(?:\.[0-9]+|[0-9]+(?:\.[0-9]*)?)(?:[eE][-+]?[0-9]+)?$`, without the `regex`
/// crate, which the small language module leaves out.
fn is_core_float(text: &str) -> bool {
    let digits = |text: &str| text.bytes().take_while(u8::is_ascii_digit).count();
    let rest = text.strip_prefix(['-', '+']).unwrap_or(text);
    let whole = digits(rest);
    let rest = &rest[whole..];
    let (fraction, rest) = match rest.strip_prefix('.') {
        Some(after) => (Some(digits(after)), &after[digits(after)..]),
        None => (None, rest),
    };
    let mantissa = match fraction {
        Some(fraction) => fraction > 0 || whole > 0,
        None => whole > 0,
    };
    let exponent = match rest.strip_prefix(['e', 'E']) {
        Some(after) => {
            let after = after.strip_prefix(['-', '+']).unwrap_or(after);
            !after.is_empty() && digits(after) == after.len()
        }
        None => rest.is_empty(),
    };
    mantissa && exponent
}

fn core_number(text: &str) -> Option<f64> {
    if let Some(hex) = text.strip_prefix("0x") {
        return (!hex.is_empty() && hex.bytes().all(|byte| byte.is_ascii_hexdigit())).then(|| {
            hex.bytes().fold(0.0, |sum, byte| {
                sum * 16.0 + f64::from((byte as char).to_digit(16).unwrap_or(0))
            })
        });
    }
    if let Some(octal) = text.strip_prefix("0o") {
        return (!octal.is_empty() && octal.bytes().all(|byte| (b'0'..=b'7').contains(&byte)))
            .then(|| {
                octal
                    .bytes()
                    .fold(0.0, |sum, byte| sum * 8.0 + f64::from(byte - b'0'))
            });
    }
    let unsigned = text.trim_start_matches(['+', '-']);
    let negative = text.starts_with('-');
    let special = match unsigned {
        ".inf" | ".Inf" | ".INF" if text.len() - unsigned.len() <= 1 => Some(f64::INFINITY),
        ".nan" | ".NaN" | ".NAN" if text == unsigned => Some(f64::NAN),
        _ => None,
    };
    if let Some(value) = special {
        return Some(if negative { -value } else { value });
    }
    if !is_core_float(text) {
        return None;
    }
    text.trim_start_matches('+').parse().ok()
}

fn number(value: f64) -> Value {
    if value.is_finite() && value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "checked to be a safe integer"
        )]
        return Value::Number(Number::from(value as i64));
    }
    // shortcut: JSON has no Infinity or NaN, so they become null; keep them if a caller needs them.
    Number::from_f64(value).map_or(Value::Null, Value::Number)
}

fn plain(text: &str) -> Value {
    match text {
        "" | "~" | "null" | "Null" | "NULL" => Value::Null,
        "true" | "True" | "TRUE" => Value::Bool(true),
        "false" | "False" | "FALSE" => Value::Bool(false),
        _ => core_number(text).map_or_else(|| Value::String(text.to_owned()), number),
    }
}

fn tag_name(tag: &Tag) -> String {
    format!("!<{}{}>", tag.handle, tag.suffix)
}

fn scalar(text: String, style: TScalarStyle, tag: Option<&Tag>) -> Result<Value, String> {
    let Some(tag) = tag else {
        return Ok(if style == TScalarStyle::Plain {
            plain(&text)
        } else {
            Value::String(text)
        });
    };
    let cannot = || format!("cannot resolve a node with {} explicit tag", tag_name(tag));
    if format!("{}{}", tag.handle, tag.suffix) == "!" {
        return Ok(Value::String(text));
    }
    if tag.handle != "tag:yaml.org,2002:" {
        return Err(format!("unknown scalar tag {}", tag_name(tag)));
    }
    match tag.suffix.as_str() {
        "str" => Ok(Value::String(text)),
        "null" => matches!(plain(&text), Value::Null)
            .then_some(Value::Null)
            .ok_or_else(cannot),
        "bool" => match plain(&text) {
            Value::Bool(flag) => Ok(Value::Bool(flag)),
            _ => Err(cannot()),
        },
        "int" | "float" => match plain(&text) {
            Value::Number(value) => Ok(Value::Number(value)),
            Value::Null if text.starts_with(['.', '+', '-']) => Ok(Value::Null),
            _ => Err(cannot()),
        },
        _ => Err(format!("unknown scalar tag {}", tag_name(tag))),
    }
}

impl Builder {
    /// Records the error; `on_event` ignores every later event, so the first error wins.
    fn fail(&mut self, message: String) {
        self.error = Some(message);
    }

    fn open(&mut self, frame: Frame, tag: Option<&Tag>, expected: &str, mark: Marker) {
        if let Some(tag) = tag
            && !(tag.handle == "tag:yaml.org,2002:" && tag.suffix == expected)
        {
            self.fail(at(&format!("unknown tag {}", tag_name(tag)), mark));
        } else if self.stack.len() + 1 >= MAX_DEPTH {
            self.fail(at(
                &format!("nesting exceeded maxDepth ({MAX_DEPTH})"),
                mark,
            ));
        }
        self.stack.push(frame);
    }

    fn add(&mut self, value: Value, anchor: usize, mark: Marker) {
        if anchor > 0 {
            self.anchors.insert(anchor, value.clone());
        }
        match self.stack.last_mut() {
            None => self.root = Some(value),
            Some(Frame::Seq(items, _)) => items.push(value),
            Some(Frame::Map(map, key @ None, _)) => {
                let name = match value {
                    Value::String(text) => text,
                    Value::Number(number) => js_string(&number),
                    Value::Bool(flag) => flag.to_string(),
                    Value::Null => "null".to_owned(),
                    Value::Array(_) | Value::Object(_) => {
                        return self
                            .fail(at("object-based map does not support complex keys", mark));
                    }
                };
                if map.contains_key(&name) {
                    return self.fail(at("duplicated mapping key", mark));
                }
                *key = Some(name);
            }
            Some(Frame::Map(map, key, _)) => {
                if let Some(name) = key.take() {
                    map.insert(name, value);
                }
            }
        }
    }

    fn close(&mut self, mark: Marker) {
        // `open` pushes a frame for every start event, so an end event always has one.
        if let Some(frame) = self.stack.pop() {
            let (value, anchor) = frame.into_value();
            self.add(value, anchor, mark);
        }
    }
}

impl MarkedEventReceiver for Builder {
    fn on_event(&mut self, event: Event, mark: Marker) {
        if self.error.is_some() {
            return;
        }
        match event {
            Event::DocumentStart => {
                self.documents += 1;
                if self.documents > 1 {
                    self.fail(at(
                        "expected a single document in the stream, but found more",
                        mark,
                    ));
                }
            }
            Event::Scalar(text, style, anchor, tag) => match scalar(text, style, tag.as_ref()) {
                Ok(value) => self.add(value, anchor, mark),
                Err(message) => self.fail(at(&message, mark)),
            },
            Event::Alias(anchor) => match self.anchors.get(&anchor).cloned() {
                Some(value) => self.add(value, 0, mark),
                None => self.fail(at("unidentified alias", mark)),
            },
            Event::SequenceStart(anchor, tag) => {
                self.open(Frame::Seq(Vec::new(), anchor), tag.as_ref(), "seq", mark);
            }
            Event::MappingStart(anchor, tag) => {
                self.open(
                    Frame::Map(Map::new(), None, anchor),
                    tag.as_ref(),
                    "map",
                    mark,
                );
            }
            Event::SequenceEnd | Event::MappingEnd => self.close(mark),
            Event::Nothing | Event::StreamStart | Event::StreamEnd | Event::DocumentEnd => {}
        }
    }
}

/// Why YAML fails to load, as `message (line:column)`; `None` when it loads or is blank.
#[cfg(feature = "language")]
pub(crate) fn yaml_error(yaml: &str) -> Option<String> {
    if yaml.trim_matches(crate::define::is_js_space).is_empty() {
        return None;
    }
    parse(yaml).err()
}

fn parse(yaml: &str) -> Result<Value, String> {
    let mut builder = Builder::default();
    Parser::new_from_str(yaml)
        .load(&mut builder, true)
        .map_err(|error: ScanError| at(error.info(), *error.marker()))?;
    if let Some(error) = builder.error {
        return Err(error);
    }
    if builder.documents == 0 {
        return Err("expected a document, but the input is empty".to_owned());
    }
    Ok(builder.root.unwrap_or(Value::Null))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn data(yaml: &str) -> Result<Value, String> {
        parse(yaml)
    }

    #[test]
    fn resolves_scalars_like_the_yaml_core_schema() {
        let cases = [
            ("a: 2024-01-01", json!({"a": "2024-01-01"})),
            ("a: yes", json!({"a": "yes"})),
            ("a: 0x1F", json!({"a": 31})),
            ("a: 0o17", json!({"a": 15})),
            ("a: 017", json!({"a": 17})),
            ("a: 1_000", json!({"a": "1_000"})),
            ("a: .inf", json!({"a": null})),
            ("a: -.Inf", json!({"a": null})),
            ("a: .NaN", json!({"a": null})),
            ("a: ~", json!({"a": null})),
            ("a: 1e3", json!({"a": 1000})),
            (
                "a: 12345678901234567890",
                json!({"a": 12_345_678_901_234_567_000.0}),
            ),
            ("<<: {b: 1}\nc: 2", json!({"<<": {"b": 1}, "c": 2})),
            ("x: &x {b: 1}\ny: *x", json!({"x": {"b": 1}, "y": {"b": 1}})),
            (
                "1: a\ntrue: b\nnull: c\n1.5: d",
                json!({"1": "a", "true": "b", "null": "c", "1.5": "d"}),
            ),
            ("- a", json!(["a"])),
            ("a: \"x\\ty\"", json!({"a": "x\ty"})),
            (
                "a: +1\nb: -.5\nc: 1.0\nd: 1.\ne: .5",
                json!({"a": 1, "b": -0.5, "c": 1, "d": 1, "e": 0.5}),
            ),
            (
                "a: True\nb: NULL\nc: tRue\nd: 1e\ne: 0x\nf: 0b101\ng: -0x1",
                json!({"a": true, "b": null, "c": "tRue", "d": "1e", "e": "0x", "f": "0b101", "g": "-0x1"}),
            ),
            (
                "a: !!str 5\nb: !!int \"12\"\nc: !!float 1\nd: !!null \"\"\ne: !!map {}\nf: !!seq []\ng: ! 5\nh: !!str\ni: !!bool true\nj: !!float .inf",
                json!({"a": "5", "b": 12, "c": 1, "d": null, "e": {}, "f": [], "g": "5", "h": "", "i": true, "j": null}),
            ),
            ("a: &x\nb: *x", json!({"a": null, "b": null})),
            ("a: '1'\nb: |\n  2\n", json!({"a": "1", "b": "2\n"})),
        ];
        for (yaml, expected) in cases {
            assert_eq!(data(yaml), Ok(expected), "{yaml}");
        }
    }

    #[test]
    fn rejects_what_js_yaml_rejects() {
        for (yaml, start) in [
            ("a: 1\na: 2", "duplicated mapping key"),
            ("[1]: a", "object-based map does not support complex keys"),
            (
                "a: !!binary aGk=",
                "unknown scalar tag !<tag:yaml.org,2002:binary>",
            ),
            ("a: !custom x", "unknown scalar tag !<!custom>"),
            (
                "a: !!bool yes",
                "cannot resolve a node with !<tag:yaml.org,2002:bool> explicit tag",
            ),
            ("a: !!null x", "cannot resolve"),
            ("a: !!int x", "cannot resolve"),
            ("a: !!set {}", "unknown tag !<tag:yaml.org,2002:set>"),
            ("a: !!map []", "unknown tag"),
            (
                "a: [[[[[[[[[[[[[[[1]]]]]]]]]]]]]]]",
                "nesting exceeded maxDepth (16)",
            ),
            ("# c", "expected a document, but the input is empty"),
            ("a: 1\n---\nb: 2", "expected a single document"),
            ("a: b: c", "mapping values are not allowed"),
            ("a: *nope", "while parsing node, found unknown anchor"),
        ] {
            let error = data(yaml).expect_err(yaml);
            assert!(error.starts_with(start), "{yaml}: {error}");
        }
        assert!(data("a: [[[[[[[[[[[[[[1]]]]]]]]]]]]]]").is_ok());
    }

    #[test]
    fn extracts_frontmatter() {
        let found = extract_frontmatter("\u{feff}---  \r\ntitle: Hi\r\n...\r\nBody");
        assert_eq!(
            found.data,
            Some(json!({"title": "Hi"}).as_object().cloned().expect("map"))
        );
        assert_eq!((found.body, found.error), ("Body", None));
        let empty = extract_frontmatter("---\n \n---");
        assert_eq!((empty.data, empty.body), (Some(Map::new()), ""));
        for text in ["Body", "---\n---\nBody", "---\na: 1"] {
            assert_eq!(
                extract_frontmatter(text),
                Frontmatter {
                    data: None,
                    body: text,
                    error: None
                }
            );
        }
        let list = extract_frontmatter("---\n- a\n---\nBody");
        assert_eq!(list.body, "---\n- a\n---\nBody");
        assert_eq!(
            list.error.as_deref(),
            Some("Frontmatter must be a YAML mapping of keys to values.")
        );
        let broken = extract_frontmatter("---\ntitle: a: b\n---\nBody");
        assert!(
            broken
                .error
                .expect("error")
                .starts_with("Frontmatter is not valid YAML: ")
        );
    }

    #[test]
    fn imports_post_fields() {
        let imported = import_post_document(
            "---\ntitle: ' Hello '\nexcerpt: Hi\ntags: 5\nx: 1\n---\n \n\nBody",
        );
        assert_eq!(
            imported,
            ImportedPost {
                title: Some("Hello".to_owned()),
                excerpt: Some("Hi".to_owned()),
                tags: None,
                body: "Body".to_owned(),
                ignored: vec!["x".to_owned()],
                error: None,
            }
        );
        assert_eq!(
            import_post_document("---\ntags: [a, 2, 1.5, true, ' ', null]\ntitle: 3\n---\n").tags,
            Some(vec!["a".to_owned(), "2".to_owned(), "1.5".to_owned()])
        );
        assert_eq!(
            import_post_document("---\ntags: 'a, ,b'\n---\nx\n").tags,
            Some(vec!["a".to_owned(), "b".to_owned()])
        );
        let broken = import_post_document("---\n- a\n---\nBody");
        assert_eq!(broken.body, "---\n- a\n---\nBody");
        assert!(broken.error.is_some() && broken.title.is_none());
    }

    #[test]
    fn keeps_the_first_error_and_reads_capitalized_booleans() {
        assert_eq!(
            extract_frontmatter("---\na: False\nb: TRUE\n---\n").data,
            Some(
                json!({"a": false, "b": true})
                    .as_object()
                    .cloned()
                    .expect("map")
            )
        );
        let both = extract_frontmatter("---\na: 1\na: 2\nb: !custom x\n---\n")
            .error
            .expect("error");
        assert!(both.contains("duplicated mapping key"), "{both}");
        let recursive = extract_frontmatter("---\na: &x [*x]\n---\n")
            .error
            .expect("error");
        assert!(recursive.contains("unidentified alias"), "{recursive}");
    }
}
