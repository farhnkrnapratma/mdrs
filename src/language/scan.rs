//! Hand-written matchers for the line patterns of the TypeScript server.
//!
//! Each function names the JavaScript pattern it reproduces. They keep the `regex` crate,
//! and its Unicode tables, out of the `@mdrs/core/language` WebAssembly module. `\s` is
//! JavaScript whitespace, `\w` is ASCII, and `.` stops at line terminators.

use super::is_js_space;

fn is_break(ch: char) -> bool {
    matches!(ch, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// `.*$`: the text holds no line terminator.
fn no_break(text: &str) -> bool {
    !text.contains(is_break)
}

fn run(text: &str, byte: u8) -> usize {
    text.bytes().take_while(|&item| item == byte).count()
}

fn spaces(text: &str) -> usize {
    text.find(|ch| !is_js_space(ch)).unwrap_or(text.len())
}

fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// `[A-Za-z][A-Za-z-]*`
fn name_len(text: &str) -> usize {
    let bytes = text.as_bytes();
    if !bytes.first().is_some_and(u8::is_ascii_alphabetic) {
        return 0;
    }
    bytes
        .iter()
        .take_while(|&&byte| byte.is_ascii_alphabetic() || byte == b'-')
        .count()
}

/// `[A-Za-z][\w-]*`
fn attribute_name_len(text: &str) -> usize {
    let bytes = text.as_bytes();
    if !bytes.first().is_some_and(u8::is_ascii_alphabetic) {
        return 0;
    }
    bytes
        .iter()
        .take_while(|&&byte| is_word(byte) || byte == b'-')
        .count()
}

/// `[A-Za-z_]\w*`
fn identifier_len(text: &str) -> usize {
    let bytes = text.as_bytes();
    if !bytes
        .first()
        .is_some_and(|&byte| byte.is_ascii_alphabetic() || byte == b'_')
    {
        return 0;
    }
    bytes.iter().take_while(|&&byte| is_word(byte)).count()
}

/// `[A-Za-z-]*$`
fn all_name_chars(text: &str) -> bool {
    text.bytes()
        .all(|byte| byte.is_ascii_alphabetic() || byte == b'-')
}

/// `^( {0,3}(?:> ?)*)`: the length of a directive line's indent and blockquote markers.
pub(super) fn prefix_len(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut index = run(text, b' ').min(3);
    while bytes.get(index) == Some(&b'>') {
        index += 1;
        if bytes.get(index) == Some(&b' ') {
            index += 1;
        }
    }
    index
}

/// An opening directive line.
pub(super) struct Open<'a> {
    pub(super) prefix: &'a str,
    pub(super) colons: &'a str,
    pub(super) name: &'a str,
    pub(super) rest: &'a str,
}

/// `^PREFIX(:{3,})([A-Za-z][A-Za-z-]*)(.*)$`
pub(super) fn open_line(text: &str) -> Option<Open<'_>> {
    let prefix = prefix_len(text);
    let colons = run(&text[prefix..], b':');
    let name_start = prefix + colons;
    let name = name_len(&text[name_start..]);
    let rest = &text[name_start + name..];
    (colons >= 3 && name > 0 && no_break(rest)).then(|| Open {
        prefix: &text[..prefix],
        colons: &text[prefix..name_start],
        name: &text[name_start..name_start + name],
        rest,
    })
}

/// `^PREFIX::([A-Za-z][A-Za-z-]*)(.*)$`: the prefix, the name and the rest.
pub(super) fn tab_line(text: &str) -> Option<(&str, &str, &str)> {
    let prefix = prefix_len(text);
    let after = text[prefix..].strip_prefix("::")?;
    let name = name_len(after);
    let rest = &after[name..];
    (name > 0 && no_break(rest)).then(|| (&text[..prefix], &after[..name], rest))
}

/// `^PREFIX(:{2,})[ \t]*$`: the prefix length and the number of colons.
pub(super) fn close_line(text: &str) -> Option<(usize, usize)> {
    let prefix = prefix_len(text);
    let colons = run(&text[prefix..], b':');
    let rest = &text[prefix + colons..];
    (colons >= 2 && rest.bytes().all(|byte| byte == b' ' || byte == b'\t'))
        .then_some((prefix, colons))
}

/// `^( {0,3})(`{3,}|~{3,})(.*)$`: the marker and the info string.
pub(super) fn fence_line(text: &str) -> Option<(&str, &str)> {
    let indent = run(text, b' ');
    if indent > 3 {
        return None;
    }
    let after = &text[indent..];
    let marker = match after.bytes().next() {
        Some(byte @ (b'`' | b'~')) => run(after, byte),
        _ => 0,
    };
    let rest = &after[marker..];
    (marker >= 3 && no_break(rest)).then(|| (&after[..marker], rest))
}

/// `^ {0,3}(#{1,6})[ \t]+`: the level and where the heading text starts.
pub(super) fn heading_line(text: &str) -> Option<(usize, usize)> {
    let indent = run(text, b' ');
    if indent > 3 {
        return None;
    }
    let level = run(&text[indent..], b'#');
    let marks = indent + level;
    let blanks = text[marks..]
        .bytes()
        .take_while(|&byte| byte == b' ' || byte == b'\t')
        .count();
    ((1..=6).contains(&level) && blanks > 0).then_some((level, marks + blanks))
}

/// `[A-Za-z][\w-]*="((?:[^"\\]|\\.)*)"` at the start of the text: the name length, the
/// value's byte span and the length of the whole attribute.
fn attribute_at(text: &str) -> Option<(usize, usize, usize, usize)> {
    let name = attribute_name_len(text);
    if name == 0 || !text[name..].starts_with("=\"") {
        return None;
    }
    let value_start = name + 2;
    let mut chars = text[value_start..].char_indices();
    while let Some((at, ch)) = chars.next() {
        match ch {
            '"' => return Some((name, value_start, value_start + at, value_start + at + 1)),
            '\\' => match chars.next() {
                Some((_, next)) if !is_break(next) => {}
                _ => return None,
            },
            _ => {}
        }
    }
    None
}

/// An attribute found by `ATTR_RE`, in byte offsets of the scanned text.
pub(super) struct Attribute {
    pub(super) start: usize,
    pub(super) name_end: usize,
    pub(super) value_start: usize,
    pub(super) value_end: usize,
    pub(super) end: usize,
}

/// `text.matchAll(/([A-Za-z][\w-]*)="((?:[^"\\]|\\.)*)"/g)`
pub(super) fn attributes(text: &str) -> Vec<Attribute> {
    let mut found = Vec::new();
    let mut index = 0;
    while index < text.len() {
        if let Some((name, value_start, value_end, length)) = attribute_at(&text[index..]) {
            found.push(Attribute {
                start: index,
                name_end: index + name,
                value_start: index + value_start,
                value_end: index + value_end,
                end: index + length,
            });
            index += length;
        } else {
            index += text[index..].chars().next().map_or(1, char::len_utf8);
        }
    }
    found
}

/// `/at position (\d+)/`: the position a define error names.
pub(super) fn error_position(message: &str) -> Option<u32> {
    message
        .match_indices("at position ")
        .find_map(|(at, marker)| {
            let digits = &message[at + marker.len()..];
            let length = digits.bytes().take_while(u8::is_ascii_digit).count();
            digits[..length].parse().ok()
        })
}

/// `^((?s:.)*) \(([0-9]+):([0-9]+)\)$`: a YAML error's reason, line and column.
pub(super) fn yaml_mark(error: &str) -> Option<(&str, u32, u32)> {
    let open = error.rfind(" (")?;
    let (line, column) = error[open + 2..].strip_suffix(')')?.split_once(':')?;
    let number = |text: &str| {
        (!text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()))
            .then(|| text.parse().ok())
            .flatten()
    };
    Some((&error[..open], number(line)?, number(column)?))
}

/// The `get()` path after its leading dot, as
/// `^(?:[A-Za-z_$][\w$-]*|\[\d+\]|\["(?:[^"\\]|\\.)*"\])(?:\.[A-Za-z_$][\w$-]*|\[\d+\]|\["…"\])*$`.
pub(super) fn is_jq_path(rest: &str) -> bool {
    fn segment(text: &str, first: bool) -> Option<usize> {
        let bytes = text.as_bytes();
        let field = |offset: usize| {
            let start = bytes.get(offset)?;
            (start.is_ascii_alphabetic() || matches!(start, b'_' | b'$')).then(|| {
                offset
                    + bytes[offset..]
                        .iter()
                        .take_while(|&&byte| is_word(byte) || matches!(byte, b'$' | b'-'))
                        .count()
            })
        };
        match bytes.first()? {
            b'[' if bytes.get(1) == Some(&b'"') => {
                let mut chars = text[2..].char_indices();
                while let Some((at, ch)) = chars.next() {
                    match ch {
                        '"' => return (bytes.get(at + 3) == Some(&b']')).then_some(at + 4),
                        '\\' => match chars.next() {
                            Some((_, next)) if !is_break(next) => {}
                            _ => return None,
                        },
                        _ => {}
                    }
                }
                None
            }
            b'[' => {
                let digits = bytes[1..]
                    .iter()
                    .take_while(|byte| byte.is_ascii_digit())
                    .count();
                (digits > 0 && bytes.get(1 + digits) == Some(&b']')).then_some(digits + 2)
            }
            b'.' if !first => field(1),
            _ if first => field(0),
            _ => None,
        }
    }
    let mut index = 0;
    let mut first = true;
    while index < rest.len() || first {
        let Some(length) = segment(&rest[index..], first) else {
            return false;
        };
        index += length;
        first = false;
    }
    true
}

/// `^PREFIX(:{3,})([A-Za-z-]*)$`: the prefix length, the colons and the typed name.
pub(super) fn directive_name(before: &str) -> Option<(usize, &str, &str)> {
    let prefix = prefix_len(before);
    let colons = run(&before[prefix..], b':');
    let typed = &before[prefix + colons..];
    (colons >= 3 && all_name_chars(typed))
        .then(|| (prefix, &before[prefix..prefix + colons], typed))
}

/// `^PREFIX::([A-Za-z-]*)$`: the prefix length.
pub(super) fn tab_name(before: &str) -> Option<usize> {
    let prefix = prefix_len(before);
    let typed = before[prefix..].strip_prefix("::")?;
    all_name_chars(typed).then_some(prefix)
}

/// An opening line being typed, in `OPEN_LINE_RE`.
pub(super) struct OpenLine<'a> {
    pub(super) colons: usize,
    pub(super) name: &'a str,
    pub(super) present: &'a str,
    pub(super) typed: &'a str,
}

/// `^PREFIX(:{2,})([A-Za-z][A-Za-z-]*)((?:\s+ATTRIBUTE)*)\s+([A-Za-z-]*)$`
pub(super) fn open_attribute_line(before: &str) -> Option<OpenLine<'_>> {
    let prefix = prefix_len(before);
    let colons = run(&before[prefix..], b':');
    let name_start = prefix + colons;
    let name = name_len(&before[name_start..]);
    if colons < 2 || name == 0 {
        return None;
    }
    let present_start = name_start + name;
    let mut index = present_start;
    loop {
        let gap = spaces(&before[index..]);
        match attribute_at(&before[index + gap..]) {
            Some((_, _, _, length)) if gap > 0 => index += gap + length,
            _ => break,
        }
    }
    let gap = spaces(&before[index..]);
    let typed = &before[index + gap..];
    (gap > 0 && all_name_chars(typed)).then(|| OpenLine {
        colons,
        name: &before[name_start..present_start],
        present: &before[present_start..index],
        typed,
    })
}

/// `^PREFIX:::(?:if|elif)\s+(.*)$`: the condition typed so far.
pub(super) fn condition(before: &str) -> Option<&str> {
    let after = before[prefix_len(before)..].strip_prefix(":::")?;
    let after = after
        .strip_prefix("if")
        .or_else(|| after.strip_prefix("elif"))?;
    let gap = spaces(after);
    let rest = &after[gap..];
    (gap > 0 && no_break(rest)).then_some(rest)
}

/// `[...present.matchAll(/([A-Za-z][\w-]*)="/g)]`: the attribute names already written.
pub(super) fn used_attributes(present: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut index = 0;
    while index < present.len() {
        let name = attribute_name_len(&present[index..]);
        if name > 0 && present[index + name..].starts_with("=\"") {
            names.push(present[index..index + name].to_ascii_lowercase());
            index += name + 2;
        } else {
            index += present[index..].chars().next().map_or(1, char::len_utf8);
        }
    }
    names
}

/// `\s*[A-Za-z_]\w*\s*:` at the start of the text: its length.
fn key_colon(text: &str) -> Option<usize> {
    let mut index = spaces(text);
    let name = identifier_len(&text[index..]);
    if name == 0 {
        return None;
    }
    index += name;
    index += spaces(&text[index..]);
    text[index..].starts_with(':').then_some(index + 1)
}

/// `^\s*[A-Za-z_]\w*\s*:(.*)$`: the value typed after a `:::define` key.
pub(super) fn define_value(before: &str) -> Option<&str> {
    let start = key_colon(before)?;
    no_break(&before[start..]).then(|| &before[start..])
}

/// `^\s*[A-Za-z_]\w*$|^\s*$`: a `:::define` line that holds at most a key.
pub(super) fn define_key_only(before: &str) -> bool {
    let rest = &before[spaces(before)..];
    rest.is_empty() || identifier_len(rest) == rest.len()
}

/// `value.replace(/^.*,\s*[A-Za-z_]\w*\s*:/, '')`: the value of the last entry on the line.
pub(super) fn after_last_key(value: &str) -> &str {
    value
        .match_indices(',')
        .rev()
        .find_map(|(at, _)| {
            let length = key_colon(&value[at + 1..])?;
            no_break(&value[..at]).then(|| &value[at + 1 + length..])
        })
        .unwrap_or(value)
}

/// `^ {0,3}:::(if|elif|else|endif)\b`: the conditional keyword of a line.
pub(super) fn conditional_keyword(text: &str) -> Option<&'static str> {
    let indent = run(text, b' ');
    if indent > 3 {
        return None;
    }
    let after = text[indent..].strip_prefix(":::")?;
    ["if", "elif", "else", "endif"].into_iter().find(|word| {
        after
            .strip_prefix(word)
            .is_some_and(|rest| !rest.bytes().next().is_some_and(is_word))
    })
}
