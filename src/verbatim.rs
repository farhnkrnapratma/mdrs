use std::collections::HashMap;

use crate::define::is_js_space;
use crate::placeholders::{OPEN, Store};

const VERBATIM: &str = "VERBATIM";

fn colon_run(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim_start_matches([' ', '\t']);
    let count = trimmed.len() - trimmed.trim_start_matches(':').len();
    (count >= 3).then(|| trimmed.split_at(count))
}

fn opening(line: &str) -> Option<&str> {
    let (colons, rest) = colon_run(line)?;
    let word = rest.get(..8)?;
    let boundary = rest[8..]
        .chars()
        .next()
        .is_none_or(|ch| !(ch.is_ascii_alphanumeric() || ch == '_'));
    (word.eq_ignore_ascii_case("verbatim") && boundary).then_some(colons)
}

fn closing(line: &str) -> Option<&str> {
    let (colons, rest) = colon_run(line)?;
    rest.trim_matches([' ', '\t']).is_empty().then_some(colons)
}

fn replace_blocks(markdown: &str, mut render: impl FnMut(&str, String) -> String) -> String {
    let lines: Vec<&str> = markdown.split('\n').collect();
    let bare: Vec<&str> = lines
        .iter()
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect();
    // Closing lines indexed by colon run, so an unclosed opener costs a binary search, not a scan.
    let mut closers: HashMap<&str, Vec<usize>> = HashMap::new();
    for (at, line) in bare.iter().enumerate() {
        if let Some(colons) = closing(line) {
            closers.entry(colons).or_default().push(at);
        }
    }
    let mut output = Vec::with_capacity(lines.len());
    let mut index = 0;
    while index < lines.len() {
        let close = opening(bare[index]).and_then(|colons| {
            let found = closers.get(colons)?;
            found
                .get(found.partition_point(|&at| at < index + 2))
                .copied()
        });
        let Some(close) = close else {
            output.push(lines[index].to_owned());
            index += 1;
            continue;
        };
        output.push(render(
            &lines[index + 1..close].join("\n"),
            lines[index..=close].join("\n"),
        ));
        index = close + 1;
    }
    output.join("\n")
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub(crate) fn extract(markdown: &str, store: &mut Store) -> String {
    replace_blocks(markdown, |content, _| {
        let html = format!("<pre>{}</pre>", escape(content.trim_matches(is_js_space)));
        format!("\n\n{}\n\n", store.key(VERBATIM, html))
    })
}

pub(crate) fn protect(markdown: &str, store: &mut Store) -> String {
    replace_blocks(markdown, |_, block| store.key(VERBATIM, block))
}

pub(crate) fn restore(html: &str, store: &Store) -> String {
    let entries = store.entries();
    let mut seen = vec![false; entries.len()];
    let mut output = String::with_capacity(html.len());
    let mut rest = html;
    // One pass over the placeholders: the first occurrence of each key sheds the `<p>` around it.
    while let Some(at) = rest.find(OPEN) {
        output.push_str(&rest[..at]);
        rest = &rest[at..];
        let Some(number) = key_number(rest).filter(|&number| {
            entries
                .get(number)
                .is_some_and(|(key, _)| !seen[number] && rest.starts_with(key.as_str()))
        }) else {
            output.push(OPEN);
            rest = &rest[OPEN.len_utf8()..];
            continue;
        };
        seen[number] = true;
        let key = entries[number].0.as_str();
        let mut tail = &rest[key.len()..];
        loop {
            let before = output.trim_end_matches(is_js_space);
            let after = tail.trim_start_matches(is_js_space);
            if !(before.ends_with("<p>") && after.starts_with("</p>")) {
                break;
            }
            output.truncate(before.len() - 3);
            tail = &after[4..];
        }
        output.push_str(key);
        rest = tail;
    }
    output.push_str(rest);
    store.restore(&output)
}

/// The number in a `VERBATIM` key starting `text`, read from a bounded prefix.
fn key_number(text: &str) -> Option<usize> {
    let digits = text
        .strip_prefix(OPEN)?
        .strip_prefix(VERBATIM)?
        .strip_prefix('_')?;
    let end = digits.find(|ch: char| !ch.is_ascii_digit())?;
    digits[..end].parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_and_protects_verbatim_blocks() {
        let source = "a\n:::verbatim\n <b>&</b>\n:::\n::::VERBATIM x\n:::\n::::\n:::verbatim\n:::\n:::verbatimx";
        let mut store = Store::default();
        let text = extract(source, &mut store);
        assert_eq!(store.entries().len(), 2);
        assert_eq!(store.entries()[0].1, "<pre>&lt;b&gt;&amp;&lt;/b&gt;</pre>");
        assert_eq!(store.entries()[1].1, "<pre>:::</pre>");
        assert!(text.ends_with(":::verbatim\n:::\n:::verbatimx"));
        let html = format!(
            "<p> {} </p>\n<p>x {}</p>",
            store.entries()[0].0,
            store.entries()[1].0
        );
        assert_eq!(
            restore(&html, &store),
            "<pre>&lt;b&gt;&amp;&lt;/b&gt;</pre>\n<p>x <pre>:::</pre></p>"
        );
        let (first, second) = (&store.entries()[0].0, &store.entries()[1].0);
        let foreign = "\u{e000}VERBATIM_9\u{e001}\u{e000}X_1\u{e001}\u{e000}";
        let html = format!("<p><p> {first} </p></p>{foreign}<p>{first}</p><p>{second}</p>");
        assert_eq!(
            restore(&html, &store),
            format!("<pre>&lt;b&gt;&amp;&lt;/b&gt;</pre>{foreign}<p>{first}</p><pre>:::</pre>")
        );
        let mut blocks = Store::default();
        let protected = protect("x\r\n:::verbatim\r\n${a}\r\n:::\r\ny", &mut blocks);
        assert_eq!(
            blocks.restore(&protected),
            "x\r\n:::verbatim\r\n${a}\r\n:::\r\ny"
        );
        assert!(!protected.contains("${a}"));
    }
}
