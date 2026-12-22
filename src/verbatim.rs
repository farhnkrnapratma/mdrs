use crate::define::is_js_space;
use crate::placeholders::Store;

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
    let mut output = Vec::with_capacity(lines.len());
    let mut index = 0;
    while index < lines.len() {
        let close = opening(bare[index]).and_then(|colons| {
            (index + 2..lines.len()).find(|&at| closing(bare[at]) == Some(colons))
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
    let mut output = html.to_owned();
    for (key, _) in store.entries() {
        while let Some(start) = output.find(key.as_str()) {
            let before = output[..start].trim_end_matches(is_js_space);
            let after = output[start + key.len()..].trim_start_matches(is_js_space);
            if before.ends_with("<p>") && after.starts_with("</p>") {
                let open = before.len() - 3;
                let close = output.len() - after.len() + 4;
                output.replace_range(open..close, key);
            } else {
                break;
            }
        }
    }
    store.restore(&output)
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
        let mut blocks = Store::default();
        let protected = protect("x\r\n:::verbatim\r\n${a}\r\n:::\r\ny", &mut blocks);
        assert_eq!(
            blocks.restore(&protected),
            "x\r\n:::verbatim\r\n${a}\r\n:::\r\ny"
        );
        assert!(!protected.contains("${a}"));
    }
}
