use std::fmt::Write as _;

use pulldown_cmark::{CowStr, Event, Tag, TagEnd};

use crate::markdown::encode_uri_component;

fn letter(index: usize) -> String {
    let mut result = Vec::new();
    let mut n = index as i64;
    while n >= 0 {
        result.push(char::from(b'a' + (n % 26) as u8));
        n = n / 26 - 1;
    }
    result.iter().rev().collect()
}

fn backrefs(id: &str, count: usize) -> String {
    if count == 1 {
        return format!(
            "<a href=\"#mdrs-fn-ref-{id}\" class=\"mdrs-footnote-backref\" aria-label=\"Back to reference\">^</a>"
        );
    }
    let mut links = String::new();
    for index in 0..count {
        let suffix = if index > 0 {
            format!("-{}", index + 1)
        } else {
            String::new()
        };
        let letter = letter(index);
        let _ = write!(
            links,
            "<a href=\"#mdrs-fn-ref-{id}{suffix}\" class=\"mdrs-footnote-backref mdrs-footnote-backref--sub\" aria-label=\"Back to reference {letter}\">{letter}</a>"
        );
    }
    format!(
        "<span class=\"mdrs-footnote-backref-static\" aria-hidden=\"true\">^</span><span class=\"mdrs-footnote-backrefs\">{links}</span>"
    )
}

struct Notes<'a> {
    definitions: Vec<(String, Vec<Event<'a>>)>,
    order: Vec<(String, usize)>,
}

impl<'a> Notes<'a> {
    fn reference(&mut self, label: &str) -> Event<'a> {
        if !self.definitions.iter().any(|(name, _)| name == label) {
            return Event::Text(CowStr::from(format!("[^{label}]")));
        }
        let position = match self.order.iter().position(|(name, _)| name == label) {
            Some(position) => position,
            None => {
                self.order.push((label.to_owned(), 0));
                self.order.len() - 1
            }
        };
        let index = self.order[position].1;
        self.order[position].1 += 1;
        let id = encode_uri_component(label);
        let suffix = if index > 0 {
            format!("-{}", index + 1)
        } else {
            String::new()
        };
        Event::Html(CowStr::from(format!(
            "<sup><a id=\"mdrs-fn-ref-{id}{suffix}\" href=\"#mdrs-fn-{id}\" data-mdrs-fn-ref aria-describedby=\"mdrs-fn-label\">[{}]</a></sup>",
            position + 1
        )))
    }

    fn map(&mut self, events: Vec<Event<'a>>) -> Vec<Event<'a>> {
        events
            .into_iter()
            .map(|event| match event {
                Event::FootnoteReference(label) => self.reference(&label),
                other => other,
            })
            .collect()
    }
}

pub(crate) fn map_footnotes(events: Vec<Event<'_>>) -> Vec<Event<'_>> {
    if !events.iter().any(|event| {
        matches!(
            event,
            Event::FootnoteReference(_) | Event::Start(Tag::FootnoteDefinition(_))
        )
    }) {
        return events;
    }
    let mut body = Vec::with_capacity(events.len());
    let mut definitions: Vec<(String, Vec<Event<'_>>)> = Vec::new();
    let mut current: Option<(String, Vec<Event<'_>>)> = None;
    for event in events {
        match event {
            Event::Start(Tag::FootnoteDefinition(label)) => {
                current = Some((label.to_string(), Vec::new()));
            }
            Event::End(TagEnd::FootnoteDefinition) => {
                if let Some((label, content)) = current.take()
                    && !definitions.iter().any(|(name, _)| *name == label)
                {
                    definitions.push((label, content));
                }
            }
            other => match current.as_mut() {
                Some((_, content)) => content.push(other),
                None => body.push(other),
            },
        }
    }
    let mut notes = Notes {
        definitions,
        order: Vec::new(),
    };
    let mut output = notes.map(body);
    if notes.order.is_empty() {
        return output;
    }
    output.push(Event::Html(CowStr::Borrowed(
        "<section class=\"mdrs-footnotes\" data-mdrs-footnotes>\n<h2 id=\"mdrs-fn-label\" class=\"mdrs-sr-only\">Footnotes</h2>\n<ol>\n",
    )));
    let mut index = 0;
    while index < notes.order.len() {
        let label = notes.order[index].0.clone();
        let content = notes
            .definitions
            .iter_mut()
            .find(|(name, _)| *name == label)
            .map(|(_, content)| std::mem::take(content))
            .unwrap_or_default();
        let mut content = notes.map(content);
        let id = encode_uri_component(&label);
        let prefix = Event::Html(CowStr::from(backrefs(&id, notes.order[index].1)));
        match content
            .iter()
            .position(|event| matches!(event, Event::Start(Tag::Paragraph)))
        {
            Some(paragraph) => content.insert(paragraph + 1, prefix),
            None => content.insert(0, prefix),
        }
        output.push(Event::Html(CowStr::from(format!(
            "<li id=\"mdrs-fn-{id}\">"
        ))));
        output.extend(content);
        output.push(Event::Html(CowStr::Borrowed("</li>\n")));
        index += 1;
    }
    output.push(Event::Html(CowStr::Borrowed("</ol>\n</section>\n")));
    output
}

#[cfg(test)]
mod tests {
    use super::letter;
    use crate::render_markdown;

    #[test]
    fn numbers_references_and_links_back_to_each_one() {
        let html = render_markdown(
            "One[^b] two[^a] again[^b] missing[^z].\n\n[^a]: - listed\n[^b]: Text.\n[^b]: Duplicate.\n[^c]: Unused.",
        )
        .unwrap();
        assert!(
            html.contains("href=\"#mdrs-fn-b\" data-mdrs-fn-ref"),
            "{html}"
        );
        assert!(html.contains("id=\"mdrs-fn-ref-b-2\""));
        assert!(html.contains("[^z]"));
        assert!(html.contains("aria-label=\"Back to reference b\">b</a>"));
        assert!(!html.contains("Unused"));
        assert!(!html.contains("Duplicate"));
    }

    #[test]
    fn matches_labels_exactly_and_drops_unreferenced_notes() {
        let html = render_markdown("Upper[^A].\n\n[^a]: Lower.").unwrap();
        assert!(html.contains("Upper[^A]."), "{html}");
        assert!(!html.contains("mdrs-footnotes"));
    }

    #[test]
    fn letters_continue_past_z() {
        assert_eq!(letter(0), "a");
        assert_eq!(letter(25), "z");
        assert_eq!(letter(26), "aa");
    }
}
