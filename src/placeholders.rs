pub(crate) const OPEN: char = '\u{e000}';
pub(crate) const CLOSE: char = '\u{e001}';

#[derive(Default)]
pub(crate) struct Store(Vec<(String, String)>);

impl Store {
    pub(crate) fn key(&mut self, kind: &str, value: String) -> String {
        let key = format!("{OPEN}{kind}_{}{CLOSE}", self.0.len());
        self.0.push((key.clone(), value));
        key
    }

    fn token(text: &str) -> Option<(&str, usize)> {
        let close = text.find(CLOSE)? + CLOSE.len_utf8();
        let number = text[..close - CLOSE.len_utf8()].rsplit('_').next()?;
        Some((&text[..close], number.parse().ok()?))
    }

    pub(crate) fn entries(&self) -> &[(String, String)] {
        &self.0
    }

    pub(crate) fn restore(&self, text: &str) -> String {
        let mut output = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(at) = rest.find(OPEN) {
            output.push_str(&rest[..at]);
            rest = &rest[at..];
            let (token, number) =
                Self::token(rest).unwrap_or((&rest[..OPEN.len_utf8()], usize::MAX));
            match self.0.get(number) {
                Some((key, value)) if key == token => output.push_str(value),
                _ => output.push_str(token),
            }
            rest = &rest[token.len()..];
        }
        output.push_str(rest);
        output
    }

    pub(crate) fn strip_tokens(text: &str) -> String {
        let mut output = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(at) = rest.find(OPEN) {
            output.push_str(&rest[..at]);
            rest = &rest[at..];
            let skip = Self::token(rest).map_or(OPEN.len_utf8(), |(token, _)| token.len());
            rest = &rest[skip..];
        }
        output.push_str(rest);
        output
    }
}

pub(crate) fn strip_placeholder_chars(text: &str) -> String {
    text.replace([OPEN, CLOSE], "")
}

fn fence_open(line: &str) -> Option<(char, usize)> {
    let trimmed = line.trim_start_matches([' ', '\t']);
    let marker = trimmed
        .chars()
        .next()
        .filter(|ch| matches!(ch, '`' | '~'))?;
    let count = trimmed.chars().take_while(|ch| *ch == marker).count();
    (count >= 3).then_some((marker, count))
}

fn fence_closes(line: &str, marker: char, count: usize) -> bool {
    let trimmed = line
        .trim_start_matches([' ', '\t'])
        .trim_end_matches('\r')
        .trim_end_matches([' ', '\t']);
    trimmed.chars().count() >= count && trimmed.chars().all(|ch| ch == marker)
}

pub(crate) fn protect_fenced_code(text: &str, store: &mut Store) -> String {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut output = Vec::with_capacity(lines.len());
    let mut index = 0;
    while index < lines.len() {
        let Some((marker, count)) = fence_open(lines[index]) else {
            output.push(lines[index].to_owned());
            index += 1;
            continue;
        };
        let mut close = index + 1;
        while close < lines.len() && !fence_closes(lines[close], marker, count) {
            close += 1;
        }
        let end = close.min(lines.len() - 1);
        output.push(store.key("FENCED_CODE", lines[index..=end].join("\n")));
        index = end + 1;
    }
    output.join("\n")
}

pub(crate) fn protect_inline_code(text: &str, store: &mut Store) -> String {
    let mut lines = Vec::new();
    for line in text.split('\n') {
        if !line.contains('`') {
            lines.push(line.to_owned());
            continue;
        }
        let mut runs = Vec::new();
        let mut at = 0;
        while let Some(start) = line[at..].find('`').map(|found| at + found) {
            let end = start
                + line[start..]
                    .find(|ch| ch != '`')
                    .unwrap_or(line.len() - start);
            runs.push((start, end));
            at = end;
        }
        let mut output = String::with_capacity(line.len());
        let mut cursor = 0;
        let mut index = 0;
        while index < runs.len() {
            let (start, end) = runs[index];
            let Some(close) =
                (index + 1..runs.len()).find(|&other| runs[other].1 - runs[other].0 == end - start)
            else {
                index += 1;
                continue;
            };
            output.push_str(&line[cursor..start]);
            output.push_str(&store.key("INLINE_CODE", line[start..runs[close].1].to_owned()));
            cursor = runs[close].1;
            index = close + 1;
        }
        output.push_str(&line[cursor..]);
        lines.push(output);
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::{Store, strip_placeholder_chars};

    #[test]
    fn restores_only_its_own_tokens() {
        let mut store = Store::default();
        let key = store.key("CODE", "`x`".to_owned());
        let foreign = "\u{e000}MATH_0\u{e001}";
        assert_eq!(
            store.restore(&format!("{key} {foreign}")),
            format!("`x` {foreign}")
        );
        assert_eq!(Store::strip_tokens(&format!("a{foreign}b")), "ab");
        assert_eq!(strip_placeholder_chars("a\u{e000}B_0\u{e001}c"), "aB_0c");
    }
}
