use crate::RenderError;

fn fence(line: &str) -> Option<(&str, &str)> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent > 3 {
        return None;
    }
    let rest = &line[indent..];
    let ch = rest.chars().next().filter(|ch| matches!(ch, '`' | '~'))?;
    let length = rest.len() - rest.trim_start_matches(ch).len();
    (length >= 3).then(|| rest.split_at(length))
}

fn is_open(line: &str) -> bool {
    let indent = line.len() - line.trim_start_matches(' ').len();
    indent <= 3
        && line[indent..]
            .get(..13)
            .is_some_and(|head| head.eq_ignore_ascii_case(":::references"))
        && line[indent + 13..].trim().is_empty()
}

pub(crate) fn extract(markdown: &str) -> Result<(String, Option<String>), RenderError> {
    let mut marker = "REFERENCESPLACEMENT".to_owned();
    while markdown.contains(&marker) {
        marker.push('X');
    }
    let mut output = Vec::new();
    let mut definitions = Vec::new();
    let mut open_fence: Option<&str> = None;
    let mut inside = false;
    let mut found = false;
    for line in markdown.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let boundary = fence(line);
        if let Some(current) = open_fence {
            if boundary.is_some_and(|(run, info)| {
                run.starts_with(&current[..1])
                    && run.len() >= current.len()
                    && info.trim().is_empty()
            }) {
                open_fence = None;
            }
        } else if let Some((run, _)) = boundary {
            open_fence = Some(run);
        } else if is_open(line) {
            if found {
                return Err(RenderError::InvalidDocument(
                    "Use only one references block per document.".to_owned(),
                ));
            }
            found = true;
            inside = true;
            output.extend([String::new(), marker.clone(), String::new()]);
            continue;
        } else if inside && line.trim() == ":::" {
            inside = false;
            continue;
        }
        if inside {
            definitions.push(line.to_owned());
        } else {
            output.push(line.to_owned());
        }
    }
    if inside {
        return Err(RenderError::InvalidDocument(
            "Close the references block with :::.".to_owned(),
        ));
    }
    if !found {
        return Ok((markdown.to_owned(), None));
    }
    output.push(String::new());
    output.append(&mut definitions);
    Ok((output.join("\n"), Some(marker)))
}

fn has_class_word(tag: &str, word: &str) -> bool {
    let Some(start) = tag.find("class=\"") else {
        return false;
    };
    let value = &tag[start + 7..];
    let value = &value[..value.find('"').unwrap_or(value.len())];
    let is_word = |ch: char| ch.is_ascii_alphanumeric() || ch == '_';
    value.match_indices(word).any(|(at, _)| {
        !value[..at].chars().next_back().is_some_and(is_word)
            && !value[at + word.len()..].chars().next().is_some_and(is_word)
    })
}

fn footnotes_section(html: &str) -> Option<(usize, usize)> {
    let mut from = 0;
    while let Some(offset) = html[from..].find("<section") {
        let start = from + offset;
        let tag_end = start + html[start..].find('>')?;
        let tag = &html[start..=tag_end];
        let bounded = tag[8..]
            .chars()
            .next()
            .is_some_and(|ch| !(ch.is_ascii_alphanumeric() || ch == '_'));
        if bounded && has_class_word(tag, "mdrs-footnotes") {
            let end = tag_end + html[tag_end..].find("</section>")? + 10;
            return Some((start, end));
        }
        from = start + 8;
    }
    None
}

fn retitle(section: &str) -> String {
    let section = section.replacen(
        "class=\"mdrs-footnotes\"",
        "class=\"mdrs-footnotes mdrs-references\"",
        1,
    );
    let Some(start) = section.find("<h2") else {
        return section;
    };
    let Some(close) = section[start..].find("</h2>").map(|at| start + at) else {
        return section;
    };
    let tag_end = start
        + section[start..]
            .find('>')
            .expect("an <h2> tag ends before </h2>");
    let mut attrs = section[start + 3..tag_end].to_owned();
    if let Some(at) = attrs.find(" class=\"")
        && let Some(end) = attrs[at + 8..].find('"')
    {
        attrs.replace_range(at..at + 8 + end + 1, "");
    }
    format!(
        "{}<h2{attrs}>References</h2>{}",
        &section[..start],
        &section[close + 5..]
    )
}

pub(crate) fn place(html: &str, marker: Option<&str>) -> String {
    let Some(marker) = marker else {
        return html.to_owned();
    };
    let (body, references) = match footnotes_section(html) {
        Some((start, end)) => (
            format!("{}{}", &html[..start], &html[end..]),
            retitle(&html[start..end]),
        ),
        None => (
            html.to_owned(),
            "<section class=\"mdrs-footnotes mdrs-references\"><h2>References</h2></section>"
                .to_owned(),
        ),
    };
    body.replacen(&format!("<p>{marker}</p>"), &references, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_definitions_after_the_body() {
        let source = "a\n   :::REFERENCES  \n[^x]: X\n```\n:::\n```\n :::\nb\n~~~~\n:::references\n~~~ x\n~~~~";
        let (text, marker) = extract(source).expect("extract");
        assert_eq!(marker.as_deref(), Some("REFERENCESPLACEMENT"));
        assert_eq!(
            text,
            "a\n\nREFERENCESPLACEMENT\n\nb\n~~~~\n:::references\n~~~ x\n~~~~\n\n[^x]: X\n```\n:::\n```"
        );
        assert_eq!(extract("x REFERENCESPLACEMENT").expect("plain").1, None);
        let (_, marker) = extract("REFERENCESPLACEMENT\n:::references\n:::").expect("marker");
        assert_eq!(marker.as_deref(), Some("REFERENCESPLACEMENTX"));
        assert_eq!(
            extract(":::references\n:::\n:::references\n:::")
                .unwrap_err()
                .to_string(),
            "Use only one references block per document."
        );
        assert_eq!(
            extract(":::references\n[^a]: b").unwrap_err().to_string(),
            "Close the references block with :::."
        );
        assert!(!is_open("    :::references"));
        assert!(!is_open(":::referencesx"));
        assert!(fence("    ```").is_none());
        assert!(fence("``").is_none());
    }

    #[test]
    fn places_the_footnotes_section_at_the_marker() {
        let html = "<p>M</p><sectionx class=\"mdrs-footnotes\"></sectionx><section class=\"other\"></section><section class=\"mdrs-footnotes\" data-mdrs-footnotes=\"\"><h2 class=\"mdrs-sr-only\" id=\"l\">Footnotes</h2><ol></ol></section>";
        assert_eq!(
            place(html, Some("M")),
            "<section class=\"mdrs-footnotes mdrs-references\" data-mdrs-footnotes=\"\"><h2 id=\"l\">References</h2><ol></ol></section><sectionx class=\"mdrs-footnotes\"></sectionx><section class=\"other\"></section>"
        );
        assert_eq!(
            place("<p>M</p>", Some("M")),
            "<section class=\"mdrs-footnotes mdrs-references\"><h2>References</h2></section>"
        );
        assert_eq!(place("<p>M</p>", None), "<p>M</p>");
        assert_eq!(
            retitle("<section class=\"mdrs-footnotes\"></section>"),
            "<section class=\"mdrs-footnotes mdrs-references\"></section>"
        );
        assert_eq!(retitle("<section><h2>x"), "<section><h2>x");
        assert_eq!(
            retitle("<section><h2 id=\"a\">x</h2></section>"),
            "<section><h2 id=\"a\">References</h2></section>"
        );
        assert!(!has_class_word("<section>", "mdrs-footnotes"));
        assert!(!has_class_word(
            "<section class=\"amdrs-footnotes\">",
            "mdrs-footnotes"
        ));
        assert!(has_class_word(
            "<section class=\"a mdrs-footnotes-x\">",
            "mdrs-footnotes"
        ));
        assert_eq!(
            footnotes_section("<section class=\"mdrs-footnotes\">"),
            None
        );
        assert_eq!(footnotes_section("<section"), None);
    }
}
