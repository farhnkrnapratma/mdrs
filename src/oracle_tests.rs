use crate::{Diagrams, RenderOptions, render_markdown_with_options};
use html5ever::tendril::StrTendril;
use html5ever::tokenizer::{
    BufferQueue, TagKind, Token, TokenSink, TokenSinkResult, Tokenizer, TokenizerOpts,
};
use std::cell::RefCell;

struct Canonical {
    out: RefCell<Vec<String>>,
    text: RefCell<String>,
    preformatted: RefCell<usize>,
}

impl Canonical {
    fn flush(&self) {
        let text = self.text.take();
        if text.is_empty() {
            return;
        }
        let piece = if *self.preformatted.borrow() > 0 {
            text
        } else {
            text.split_whitespace().collect::<Vec<_>>().join(" ")
        };
        if !piece.is_empty() {
            self.out.borrow_mut().push(piece);
        }
    }
}

impl TokenSink for Canonical {
    type Handle = ();

    fn process_token(&self, token: Token, _line: u64) -> TokenSinkResult<()> {
        if let Token::CharacterTokens(text) = &token {
            self.text.borrow_mut().push_str(text);
            return TokenSinkResult::Continue;
        }
        self.flush();
        let mut out = self.out.borrow_mut();
        match token {
            Token::TagToken(tag) => {
                let name = tag.name.to_string();
                let keeps_space = matches!(name.as_str(), "pre" | "textarea");
                let void = matches!(
                    name.as_str(),
                    "area"
                        | "br"
                        | "col"
                        | "embed"
                        | "hr"
                        | "img"
                        | "input"
                        | "link"
                        | "meta"
                        | "source"
                        | "track"
                        | "wbr"
                );
                match tag.kind {
                    TagKind::StartTag => {
                        let mut attrs: Vec<String> = tag
                            .attrs
                            .iter()
                            .map(|attr| {
                                format!(" {}={:?}", attr.name.local, attr.value.to_string())
                            })
                            .collect();
                        attrs.sort();
                        out.push(format!("<{name}{}>", attrs.concat()));
                        if tag.self_closing && !void {
                            out.push(format!("</{name}>"));
                        } else if keeps_space {
                            *self.preformatted.borrow_mut() += 1;
                        }
                    }
                    TagKind::EndTag if void => {}
                    TagKind::EndTag => {
                        if keeps_space {
                            let mut depth = self.preformatted.borrow_mut();
                            *depth = depth.saturating_sub(1);
                        }
                        out.push(format!("</{name}>"));
                    }
                }
            }
            Token::CharacterTokens(_) => {}
            Token::CommentToken(_) | Token::DoctypeToken(_) | Token::NullCharacterToken => {}
            Token::EOFToken | Token::ParseError(_) => {}
        }
        TokenSinkResult::Continue
    }
}

pub(crate) fn canonical(html: &str) -> String {
    let sink = Canonical {
        out: RefCell::new(Vec::new()),
        text: RefCell::new(String::new()),
        preformatted: RefCell::new(0),
    };
    let tokenizer = Tokenizer::new(sink, TokenizerOpts::default());
    let queue = BufferQueue::default();
    queue.push_back(StrTendril::from_slice(html));
    let _ = tokenizer.feed(&queue);
    tokenizer.end();
    tokenizer.sink.flush();
    let mut text = String::new();
    for piece in tokenizer.sink.out.take() {
        let tag = piece.starts_with('<');
        if !tag && !text.is_empty() && !text.ends_with('>') {
            text.push(' ');
        }
        text.push_str(&piece);
    }
    text
}

fn first_difference(name: &str, expected: &str, actual: &str) -> String {
    let at = expected
        .char_indices()
        .zip(actual.chars())
        .find(|((_, a), b)| a != b)
        .map_or(expected.len().min(actual.len()), |((index, _), _)| index);
    let from = expected[..at]
        .char_indices()
        .rev()
        .nth(60)
        .map_or(0, |(index, _)| index);
    let excerpt = |text: &str| {
        text.get(from..)
            .unwrap_or("")
            .chars()
            .take(200)
            .collect::<String>()
    };
    format!(
        "{name}\n  expected: …{}\n  actual:   …{}",
        excerpt(expected),
        excerpt(actual)
    )
}

#[test]
fn renders_the_syntax_guide_snapshot() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../tests/fixtures/render.json")).expect("fixture");
    let text = |value: &serde_json::Value| value.as_str().expect("string").to_owned();
    let options = RenderOptions {
        internal_origins: fixture["options"]["internalOrigins"]
            .as_array()
            .expect("origins")
            .iter()
            .map(text)
            .collect(),
        diagrams: Diagrams::Placeholder,
    };
    let mut differences = Vec::new();
    for case in fixture["cases"].as_array().expect("cases") {
        let (name, source, expected) = (
            text(&case["name"]),
            text(&case["source"]),
            text(&case["html"]),
        );
        let html = render_markdown_with_options(&source, &options).expect("render");
        if html != expected {
            differences.push(first_difference(&name, &expected, &html));
        }
    }
    assert!(
        differences.is_empty(),
        "differs from tests/fixtures/render.json (bun run gen:fixtures updates it):\n{}",
        differences.join("\n")
    );
}
