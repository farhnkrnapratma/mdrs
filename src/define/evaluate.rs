use rustc_hash::FxHashMap;

use super::ast::{Expr, Part, Segment};
use super::fetcher::DocumentFetcher;
use super::identifiers::is_valid_identifier;
use super::values::{Value, insert, js_number, walk_path};

pub(crate) type Scope = FxHashMap<String, Value>;

pub(super) struct Context<'a, 'f> {
    pub(super) scope: &'a Scope,
    pub(super) allow_this: bool,
    pub(super) fetcher: &'a DocumentFetcher<'f>,
}

enum JsonSegment {
    Index(f64),
    Name(String),
}

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

fn parse_json_path(path: &str) -> Result<Vec<JsonSegment>, String> {
    if !path.starts_with('.') {
        return Err(format!("get() path '{path}' must start with '.'"));
    }
    if path == "." {
        return Err(format!(
            "get() path '{path}' must select a value, e.g. '.name'"
        ));
    }
    let mut segments = Vec::new();
    let mut rest = path;
    while !rest.is_empty() {
        let start = utf16_len(&path[..path.len() - rest.len()]);
        let invalid = || format!("Invalid get() path '{path}' at position {start}");
        let bracket = rest.strip_prefix('.').unwrap_or(rest).strip_prefix('[');
        if let Some(inner) = bracket {
            let digits = inner.len() - inner.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            if digits > 0 && inner[digits..].starts_with(']') {
                segments.push(JsonSegment::Index(
                    inner[..digits].parse().unwrap_or(f64::NAN),
                ));
                rest = &inner[digits + 1..];
                continue;
            }
            if let Some(end) = quoted_end(inner)
                && inner[end..].starts_with(']')
            {
                let name = serde_json::from_str(&inner[..end]).map_err(|_| invalid())?;
                segments.push(JsonSegment::Name(name));
                rest = &inner[end + 1..];
                continue;
            }
        }
        let name = rest.strip_prefix('.').ok_or_else(invalid)?;
        let length = name
            .char_indices()
            .find(|&(at, ch)| {
                !(ch.is_ascii_alphabetic()
                    || ch == '_'
                    || ch == '$'
                    || (at > 0 && ch.is_ascii_digit()))
            })
            .map_or(name.len(), |(at, _)| at);
        if length == 0 {
            return Err(invalid());
        }
        segments.push(JsonSegment::Name(name[..length].to_owned()));
        rest = &name[length..];
    }
    Ok(segments)
}

fn quoted_end(text: &str) -> Option<usize> {
    let mut chars = text.char_indices();
    if chars.next()?.1 != '"' {
        return None;
    }
    while let Some((at, ch)) = chars.next() {
        match ch {
            '"' => return Some(at + 1),
            '\\' => {
                chars.next()?;
            }
            _ => {}
        }
    }
    None
}

pub(super) fn select_json(
    data: &serde_json::Value,
    path: &str,
) -> Result<serde_json::Value, String> {
    let mut current = data;
    for segment in parse_json_path(path)? {
        current = match segment {
            JsonSegment::Index(index) => {
                let serde_json::Value::Array(items) = current else {
                    return Err(format!(
                        "Cannot index a non-array value with [{}]",
                        js_number(index)
                    ));
                };
                if index >= items.len() as f64 {
                    return Err(format!("Index [{}] is out of range", js_number(index)));
                }
                &items[index as usize]
            }
            JsonSegment::Name(name) => {
                let serde_json::Value::Object(entries) = current else {
                    return Err(format!(
                        "Cannot access property '{name}' on a non-object value"
                    ));
                };
                entries
                    .get(&name)
                    .ok_or_else(|| format!("Property '{name}' does not exist"))?
            }
        };
    }
    Ok(current.clone())
}

impl Context<'_, '_> {
    fn scope_value(&self, name: &str) -> Result<Value, String> {
        self.scope.get(name).cloned().ok_or_else(|| {
            if self.allow_this {
                format!("'{name}' is undefined, or referenced before it was defined")
            } else {
                format!("'{name}' is undefined")
            }
        })
    }

    fn reference(&self, root: &str, path: &[Segment]) -> Result<Value, String> {
        if root == "this" {
            if !self.allow_this {
                return Err("this.* is only valid inside a :::define block".to_owned());
            }
            let Some(Segment::Prop(name)) = path.first() else {
                return Err("this must be followed by a property name, e.g. this.name".to_owned());
            };
            let base = self.scope.get(name).ok_or_else(|| {
                format!("'{name}' is undefined, or referenced before it was defined")
            })?;
            return walk_path(base, &path[1..]);
        }
        if root == "get" {
            return Err("get must be called as get('https://…', '.path')".to_owned());
        }
        if self.allow_this {
            return Err(format!(
                "'{root}' is not valid here — use this.{root} inside :::define"
            ));
        }
        let base = self
            .scope
            .get(root)
            .ok_or_else(|| format!("'{root}' is undefined"))?;
        walk_path(base, path)
    }

    fn get(&self, url: &Expr, path: &Expr) -> Result<Value, String> {
        let (Value::Str(url), Value::Str(path)) = (self.evaluate(url)?, self.evaluate(path)?)
        else {
            return Err("get() takes a URL string and a path string".to_owned());
        };
        match select_json(&self.fetcher.get(&url)?, &path)? {
            serde_json::Value::String(text) => Ok(Value::Str(text)),
            serde_json::Value::Number(number) => {
                Ok(Value::Number(number.as_f64().unwrap_or(f64::NAN)))
            }
            serde_json::Value::Bool(flag) => Ok(Value::Bool(flag)),
            _ => Err(format!(
                "get('{url}', '{path}') must resolve to a string, number or boolean"
            )),
        }
    }

    fn boolean(&self, expr: &Expr, op: &str) -> Result<bool, String> {
        match self.evaluate(expr)? {
            Value::Bool(flag) => Ok(flag),
            _ => Err(format!("'{op}' requires boolean operands")),
        }
    }

    fn binary(&self, op: &str, left: &Expr, right: &Expr) -> Result<Value, String> {
        match op {
            "&&" => {
                return Ok(Value::Bool(
                    self.boolean(left, op)? && self.boolean(right, op)?,
                ));
            }
            "||" => {
                return Ok(Value::Bool(
                    self.boolean(left, op)? || self.boolean(right, op)?,
                ));
            }
            _ => {}
        }
        let left = self.evaluate(left)?;
        let right = self.evaluate(right)?;
        match op {
            "==" => return Ok(Value::Bool(left.equals(&right))),
            "!=" => return Ok(Value::Bool(!left.equals(&right))),
            "+" => {
                return match (&left, &right) {
                    (Value::Str(_), _) | (_, Value::Str(_)) => {
                        Ok(Value::Str(left.display() + &right.display()))
                    }
                    (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a + b)),
                    _ => Err("'+' requires two numbers or at least one string".to_owned()),
                };
            }
            _ => {}
        }
        let (Value::Number(a), Value::Number(b)) = (left, right) else {
            return Err(format!("'{op}' requires two number operands"));
        };
        Ok(match op {
            "-" => Value::Number(a - b),
            "*" => Value::Number(a * b),
            "/" => Value::Number(a / b),
            "%" => Value::Number(a % b),
            ">" => Value::Bool(a > b),
            "<" => Value::Bool(a < b),
            ">=" => Value::Bool(a >= b),
            _ => Value::Bool(a <= b),
        })
    }

    pub(super) fn evaluate(&self, expr: &Expr) -> Result<Value, String> {
        match expr {
            Expr::Number(value) => Ok(Value::Number(*value)),
            Expr::Str(value) => Ok(Value::Str(value.clone())),
            Expr::Bool(value) => Ok(Value::Bool(*value)),
            Expr::Template(parts) => {
                let mut text = String::new();
                for part in parts {
                    match part {
                        Part::Text(value) => text.push_str(value),
                        Part::Variable(name) => text.push_str(&self.scope_value(name)?.display()),
                        Part::Expression(expr) => text.push_str(&self.evaluate(expr)?.display()),
                    }
                }
                Ok(Value::Str(text))
            }
            Expr::Ternary {
                test,
                consequent,
                alternate,
            } => match self.evaluate(test)? {
                Value::Bool(true) => self.evaluate(consequent),
                Value::Bool(false) => self.evaluate(alternate),
                _ => Err("'? :' requires a boolean condition".to_owned()),
            },
            Expr::Array(items) => Ok(Value::Array(
                items
                    .iter()
                    .map(|item| self.evaluate(item))
                    .collect::<Result<_, _>>()?,
            )),
            Expr::Object(entries) => {
                let mut object = Vec::with_capacity(entries.len());
                for (key, value) in entries {
                    if !is_valid_identifier(key) {
                        return Err(format!("'{key}' is not a valid object key"));
                    }
                    let value = self.evaluate(value)?;
                    insert(&mut object, key.clone(), value);
                }
                Ok(Value::Object(object))
            }
            Expr::Reference { root, path } => self.reference(root, path),
            Expr::Get { url, path } => self.get(url, path),
            Expr::Not(operand) => match self.evaluate(operand)? {
                Value::Bool(flag) => Ok(Value::Bool(!flag)),
                _ => Err("'!' requires a boolean operand".to_owned()),
            },
            Expr::Negate(operand) => match self.evaluate(operand)? {
                Value::Number(number) => Ok(Value::Number(-number)),
                _ => Err("unary '-' requires a number operand".to_owned()),
            },
            Expr::Binary { op, left, right } => self.binary(op, left, right),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::fetcher::NoFetcher;
    use super::super::parser::Parser;
    use super::*;

    fn data(url: &str) -> Result<serde_json::Value, String> {
        if url.contains("fail") {
            return Err("offline".to_owned());
        }
        Ok(serde_json::json!({
            "name": "Ann",
            "count": 3,
            "ok": true,
            "list": ["a", "b"],
            "nested": { "k y": null },
        }))
    }

    fn run(source: &str, allow_this: bool) -> Result<String, String> {
        let mut scope = Scope::default();
        scope.insert("n".to_owned(), Value::Number(2.0));
        scope.insert("s".to_owned(), Value::Str("x".to_owned()));
        scope.insert(
            "o".to_owned(),
            Value::Object(vec![(
                "list".to_owned(),
                Value::Array(vec![Value::Bool(true)]),
            )]),
        );
        let fetcher = DocumentFetcher::new(&data);
        let context = Context {
            scope: &scope,
            allow_this,
            fetcher: &fetcher,
        };
        context
            .evaluate(&Parser::complete(source)?)
            .map(|value| value.display())
    }

    #[test]
    fn evaluates_expressions() {
        let cases = [
            ("n + 1", "3"),
            ("s + n", "x2"),
            ("n - 1 * 3 / 3 % 2", "1"),
            ("n > 1 && n < 3 && n >= 2 && n <= 2", "true"),
            ("false && missing", "false"),
            ("true || missing", "true"),
            ("false || n == 2", "true"),
            ("[1] == [1] && [1] != [2]", "true"),
            ("n == 2 ? 'yes' : 'no'", "yes"),
            ("n != 2 ? 'yes' : 'no'", "no"),
            ("!false", "true"),
            ("-n", "-2"),
            ("\"$s-${n * 2}\"", "x-4"),
            ("{ a: 1, a: 2, b: [n] }", r#"{"a":2,"b":[2]}"#),
            ("o.list.length", "1"),
            ("get('https://data.example/', '.name')", "Ann"),
            ("get('https://data.example/', '.count')", "3"),
            ("get('https://data.example/', '.ok')", "true"),
            ("get('https://data.example/', '.list[1]')", "b"),
        ];
        for (source, expected) in cases {
            assert_eq!(run(source, false).as_deref(), Ok(expected), "{source}");
        }
    }

    #[test]
    fn reports_evaluation_errors() {
        let cases = [
            ("1 && true", "'&&' requires boolean operands"),
            ("true && 1", "'&&' requires boolean operands"),
            ("1 || true", "'||' requires boolean operands"),
            (
                "true + true",
                "'+' requires two numbers or at least one string",
            ),
            ("'a' - 1", "'-' requires two number operands"),
            ("1 ? 2 : 3", "'? :' requires a boolean condition"),
            ("!1", "'!' requires a boolean operand"),
            ("-'a'", "unary '-' requires a number operand"),
            ("{ if: 1 }", "'if' is not a valid object key"),
            ("missing", "'missing' is undefined"),
            ("[1, missing]", "'missing' is undefined"),
            ("\"$missing\"", "'missing' is undefined"),
            ("this.n", "this.* is only valid inside a :::define block"),
            ("get", "get must be called as get('https://…', '.path')"),
            ("get(1, '.a')", "get() takes a URL string and a path string"),
            ("get('https://fail.example/', '.a')", "offline"),
            (
                "get('https://data.example/', '.nested')",
                "get('https://data.example/', '.nested') must resolve to a string, number or boolean",
            ),
            (
                "get('https://data.example/', \".nested[\\\"k y\\\"]\")",
                "get('https://data.example/', '.nested[\"k y\"]') must resolve to a string, number or boolean",
            ),
        ];
        for (source, expected) in cases {
            assert_eq!(run(source, false), Err(expected.to_owned()), "{source}");
        }
        let defines = [
            ("this.n + 1", Ok("3".to_owned())),
            (
                "this",
                Err("this must be followed by a property name, e.g. this.name".to_owned()),
            ),
            (
                "this[0]",
                Err("this must be followed by a property name, e.g. this.name".to_owned()),
            ),
            (
                "this.later",
                Err("'later' is undefined, or referenced before it was defined".to_owned()),
            ),
            (
                "\"$later\"",
                Err("'later' is undefined, or referenced before it was defined".to_owned()),
            ),
            (
                "n",
                Err("'n' is not valid here — use this.n inside :::define".to_owned()),
            ),
        ];
        for (source, expected) in defines {
            assert_eq!(run(source, true), expected, "{source}");
        }
    }

    #[test]
    fn selects_json_paths() {
        let value = serde_json::json!({ "a": [{ "b c": 1 }], "$x": 2 });
        let select = |path: &str| select_json(&value, path);
        assert_eq!(select(".a[0][\"b c\"]"), Ok(serde_json::json!(1)));
        assert_eq!(select(".a.[0]"), Ok(serde_json::json!({ "b c": 1 })));
        assert_eq!(select(".$x"), Ok(serde_json::json!(2)));
        let errors = [
            ("a", "get() path 'a' must start with '.'"),
            (".", "get() path '.' must select a value, e.g. '.name'"),
            (".a[x]", "Invalid get() path '.a[x]' at position 2"),
            (
                ".a[\"x\\u\"]",
                "Invalid get() path '.a[\"x\\u\"]' at position 2",
            ),
            (".a.1", "Invalid get() path '.a.1' at position 2"),
            (".a[1]", "Index [1] is out of range"),
            (".$x[0]", "Cannot index a non-array value with [0]"),
            (".a.b", "Cannot access property 'b' on a non-object value"),
            (".z", "Property 'z' does not exist"),
        ];
        for (path, expected) in errors {
            assert_eq!(select(path), Err(expected.to_owned()), "{path}");
        }
        assert_eq!(quoted_end("\"open"), None);
        assert_eq!(quoted_end("\"\\"), None);
        assert_eq!(quoted_end("x"), None);
        let none = DocumentFetcher::new(&NoFetcher);
        assert!(none.get("https://a.example/").is_err());
    }
}
