use std::fmt::Write;

use super::ast::Segment;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    Str(String),
    Number(f64),
    Bool(bool),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

impl Value {
    pub(super) fn type_name(&self) -> &'static str {
        match self {
            Self::Str(_) => "string",
            Self::Number(_) => "number",
            Self::Bool(_) => "boolean",
            Self::Array(_) => "array",
            Self::Object(_) => "object",
        }
    }

    pub(super) fn display(&self) -> String {
        match self {
            Self::Str(value) => value.clone(),
            Self::Number(value) => js_number(*value),
            Self::Bool(value) => value.to_string(),
            Self::Array(_) | Self::Object(_) => {
                let mut output = String::new();
                self.write_json(&mut output);
                output
            }
        }
    }

    fn write_json(&self, output: &mut String) {
        match self {
            Self::Str(value) => {
                output.push_str(&serde_json::Value::from(value.as_str()).to_string())
            }
            Self::Number(value) if value.is_finite() => output.push_str(&js_number(*value)),
            Self::Number(_) => output.push_str("null"),
            Self::Bool(value) => {
                let _ = write!(output, "{value}");
            }
            Self::Array(items) => {
                output.push('[');
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        output.push(',');
                    }
                    item.write_json(output);
                }
                output.push(']');
            }
            Self::Object(entries) => {
                output.push('{');
                for (index, (key, value)) in entries.iter().enumerate() {
                    if index > 0 {
                        output.push(',');
                    }
                    Self::Str(key.clone()).write_json(output);
                    output.push(':');
                    value.write_json(output);
                }
                output.push('}');
            }
        }
    }

    pub(super) fn equals(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Array(left), Self::Array(right)) => {
                left.len() == right.len() && left.iter().zip(right).all(|(a, b)| a.equals(b))
            }
            (Self::Object(left), Self::Object(right)) => {
                left.len() == right.len()
                    && left.iter().all(|(key, value)| {
                        property(right, key).is_some_and(|other| value.equals(other))
                    })
            }
            (Self::Str(left), Self::Str(right)) => left == right,
            (Self::Number(left), Self::Number(right)) => left == right,
            (Self::Bool(left), Self::Bool(right)) => left == right,
            _ => false,
        }
    }
}

pub(super) fn property<'a>(entries: &'a [(String, Value)], name: &str) -> Option<&'a Value> {
    entries
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value)
}

pub(super) fn insert(entries: &mut Vec<(String, Value)>, key: String, value: Value) {
    match entries.iter_mut().find(|(existing, _)| *existing == key) {
        Some(entry) => entry.1 = value,
        None => entries.push((key, value)),
    }
}

pub(crate) fn js_number(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_owned();
    }
    if value.is_infinite() {
        return if value > 0.0 { "Infinity" } else { "-Infinity" }.to_owned();
    }
    if value == 0.0 {
        return "0".to_owned();
    }
    let sign = if value < 0.0 { "-" } else { "" };
    let scientific = format!("{:e}", value.abs());
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let count = digits.len() as i32;
    let point = exponent + 1;
    let body = if count <= point && point <= 21 {
        format!("{digits}{}", "0".repeat((point - count) as usize))
    } else if 0 < point && point <= 21 {
        format!(
            "{}.{}",
            &digits[..point as usize],
            &digits[point as usize..]
        )
    } else if -6 < point && point <= 0 {
        format!("0.{}{digits}", "0".repeat((-point) as usize))
    } else {
        let sign = if point - 1 < 0 { '-' } else { '+' };
        let tail = if count > 1 {
            format!("{}.{}", &digits[..1], &digits[1..])
        } else {
            digits
        };
        format!("{tail}e{sign}{}", (point - 1).abs())
    };
    format!("{sign}{body}")
}

pub(super) fn walk_path(base: &Value, path: &[Segment]) -> Result<Value, String> {
    let mut current = base.clone();
    for segment in path {
        current = match (segment, current) {
            (Segment::Prop(name), Value::Array(items)) if name == "length" => {
                Value::Number(items.len() as f64)
            }
            (Segment::Prop(name), Value::Object(entries)) => property(&entries, name)
                .cloned()
                .ok_or_else(|| format!("Property '{name}' does not exist"))?,
            (Segment::Prop(name), _) => {
                return Err(format!(
                    "Cannot access property '{name}' on a non-object value"
                ));
            }
            (Segment::Index(index), Value::Array(items)) => {
                if index.fract() != 0.0 || *index < 0.0 || *index >= items.len() as f64 {
                    return Err(format!("Index [{}] is out of range", js_number(*index)));
                }
                items[*index as usize].clone()
            }
            (Segment::Index(index), _) => {
                return Err(format!(
                    "Cannot index a non-array value with [{}]",
                    js_number(*index)
                ));
            }
            (Segment::Key(key), Value::Object(entries)) => property(&entries, key)
                .cloned()
                .ok_or_else(|| format!("Key '{key}' does not exist"))?,
            (Segment::Key(key), _) => {
                return Err(format!("Cannot access key '{key}' on a non-object value"));
            }
        };
    }
    Ok(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_numbers_like_javascript() {
        let cases = [
            (0.0, "0"),
            (-0.0, "0"),
            (3.0, "3"),
            (-2.5, "-2.5"),
            (0.1 + 0.2, "0.30000000000000004"),
            (1e21, "1e+21"),
            (123e20, "1.23e+22"),
            (1e20, "100000000000000000000"),
            (1e-7, "1e-7"),
            (1.5e-7, "1.5e-7"),
            (0.000001, "0.000001"),
            (f64::NAN, "NaN"),
            (f64::INFINITY, "Infinity"),
            (f64::NEG_INFINITY, "-Infinity"),
        ];
        for (value, expected) in cases {
            assert_eq!(js_number(value), expected, "{value}");
        }
    }

    #[test]
    fn serializes_and_compares_values() {
        let names: Vec<_> = [
            Value::Str(String::new()),
            Value::Number(0.0),
            Value::Bool(true),
            Value::Array(Vec::new()),
            Value::Object(Vec::new()),
        ]
        .iter()
        .map(Value::type_name)
        .collect();
        assert_eq!(names, ["string", "number", "boolean", "array", "object"]);
        let value = Value::Object(vec![
            (
                "a".to_owned(),
                Value::Array(vec![Value::Number(1.0), Value::Bool(true)]),
            ),
            ("b".to_owned(), Value::Str("x\"y".to_owned())),
            ("c".to_owned(), Value::Number(f64::NAN)),
        ]);
        assert_eq!(value.display(), r#"{"a":[1,true],"b":"x\"y","c":null}"#);
        assert!(!value.equals(&value.clone()));
        let plain = Value::Object(vec![("a".to_owned(), Value::Number(1.0))]);
        assert!(plain.equals(&plain.clone()));
        assert!(!plain.equals(&Value::Object(vec![("b".to_owned(), Value::Number(1.0))])));
        assert!(!Value::Array(vec![]).equals(&Value::Array(vec![Value::Bool(true)])));
        assert!(!Value::Str("1".to_owned()).equals(&Value::Number(1.0)));
        let mut entries = vec![("a".to_owned(), Value::Number(1.0))];
        insert(&mut entries, "a".to_owned(), Value::Number(2.0));
        insert(&mut entries, "b".to_owned(), Value::Number(3.0));
        assert_eq!(entries[0].1, Value::Number(2.0));
        assert_eq!(entries.len(), 2);
    }

    #[test]
    fn walks_paths_with_javascript_errors() {
        let value = Value::Object(vec![(
            "list".to_owned(),
            Value::Array(vec![Value::Str("x".to_owned())]),
        )]);
        let prop = |name: &str| Segment::Prop(name.to_owned());
        assert_eq!(
            walk_path(&value, &[prop("list"), prop("length")]),
            Ok(Value::Number(1.0))
        );
        assert_eq!(
            walk_path(&value, &[prop("list"), Segment::Index(0.0)]),
            Ok(Value::Str("x".to_owned()))
        );
        assert_eq!(
            walk_path(&value, &[prop("list"), prop("length"), prop("x")]),
            Err("Cannot access property 'x' on a non-object value".to_owned())
        );
        assert_eq!(
            walk_path(&value, &[prop("nope")]),
            Err("Property 'nope' does not exist".to_owned())
        );
        assert_eq!(
            walk_path(&value, &[Segment::Index(0.0)]),
            Err("Cannot index a non-array value with [0]".to_owned())
        );
        assert_eq!(
            walk_path(&value, &[prop("list"), Segment::Index(1.5)]),
            Err("Index [1.5] is out of range".to_owned())
        );
        assert_eq!(
            walk_path(
                &value,
                &[Segment::Key("list".to_owned()), Segment::Index(0.0)]
            ),
            Ok(Value::Str("x".to_owned()))
        );
        assert_eq!(
            walk_path(&value, &[Segment::Key("gone".to_owned())]),
            Err("Key 'gone' does not exist".to_owned())
        );
        assert_eq!(
            walk_path(&Value::Bool(true), &[Segment::Key("k".to_owned())]),
            Err("Cannot access key 'k' on a non-object value".to_owned())
        );
    }
}
