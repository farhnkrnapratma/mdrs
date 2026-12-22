#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Number,
    Str,
    Boolean,
    Ident,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    LParen,
    RParen,
    Colon,
    Dot,
    Comma,
    Newline,
    Eq,
    Neq,
    Gte,
    Lte,
    Gt,
    Lt,
    And,
    Or,
    Not,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Question,
    Template,
    Eof,
}

impl Kind {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Number => "NUMBER",
            Self::Str => "STRING",
            Self::Boolean => "BOOLEAN",
            Self::Ident => "IDENT",
            Self::LBrace => "LBRACE",
            Self::RBrace => "RBRACE",
            Self::LBracket => "LBRACKET",
            Self::RBracket => "RBRACKET",
            Self::LParen => "LPAREN",
            Self::RParen => "RPAREN",
            Self::Colon => "COLON",
            Self::Dot => "DOT",
            Self::Comma => "COMMA",
            Self::Newline => "NEWLINE",
            Self::Eq => "EQ",
            Self::Neq => "NEQ",
            Self::Gte => "GTE",
            Self::Lte => "LTE",
            Self::Gt => "GT",
            Self::Lt => "LT",
            Self::And => "AND",
            Self::Or => "OR",
            Self::Not => "NOT",
            Self::Plus => "PLUS",
            Self::Minus => "MINUS",
            Self::Star => "STAR",
            Self::Slash => "SLASH",
            Self::Percent => "PERCENT",
            Self::Question => "QUESTION",
            Self::Template => "TEMPLATE",
            Self::Eof => "EOF",
        }
    }
}

#[derive(Debug, PartialEq)]
pub(crate) enum RawPart {
    Text(String),
    Variable(String),
    Expression(String),
}

#[derive(Debug)]
pub(crate) struct Token {
    pub(crate) kind: Kind,
    pub(crate) value: String,
    pub(crate) pos: usize,
    pub(crate) parts: Vec<RawPart>,
}

pub(crate) struct Source {
    chars: Vec<char>,
    offsets: Vec<usize>,
}

impl Source {
    pub(crate) fn new(text: &str) -> Self {
        let chars: Vec<char> = text.chars().collect();
        let mut offsets = Vec::with_capacity(chars.len() + 1);
        let mut offset = 0;
        for ch in &chars {
            offsets.push(offset);
            offset += ch.len_utf16();
        }
        offsets.push(offset);
        Self { chars, offsets }
    }

    pub(crate) fn len(&self) -> usize {
        self.chars.len()
    }

    pub(crate) fn at(&self, index: usize) -> Option<char> {
        self.chars.get(index).copied()
    }

    pub(crate) fn slice(&self, start: usize, end: usize) -> String {
        self.chars[start..end].iter().collect()
    }

    fn pos(&self, index: usize) -> usize {
        self.offsets[index.min(self.chars.len())]
    }

    fn skip_quoted(&self, start: usize) -> usize {
        let quote = self.chars[start];
        let mut index = start + 1;
        while index < self.len() && self.chars[index] != quote {
            index += if self.chars[index] == '\\' { 2 } else { 1 };
        }
        index
    }

    pub(crate) fn expression_end(&self, open: usize, limit: usize) -> Option<usize> {
        let mut depth = 0isize;
        let mut index = open;
        let end = self.len().min(limit);
        while index < end {
            match self.chars[index] {
                '"' | '\'' => {
                    index = self.skip_quoted(index) + 1;
                    continue;
                }
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(index);
                    }
                }
                _ => {}
            }
            index += 1;
        }
        None
    }
}

fn is_ident_start(ch: char) -> bool {
    ch.is_ascii_alphabetic() || ch == '_'
}

fn is_ident_part(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}

fn read_single_quoted(source: &Source, start: usize) -> Result<(String, usize), String> {
    let mut value = String::new();
    let mut index = start + 1;
    while index < source.len() && source.chars[index] != '\'' {
        match (source.chars[index], source.at(index + 1)) {
            ('\\', Some(next @ ('\'' | '\\'))) => {
                value.push(next);
                index += 2;
            }
            (ch, _) => {
                value.push(ch);
                index += 1;
            }
        }
    }
    if index >= source.len() {
        return Err(format!(
            "Unterminated string literal at position {}",
            source.pos(start)
        ));
    }
    Ok((value, index + 1))
}

fn read_expansion(source: &Source, at: usize) -> Result<Option<(RawPart, usize)>, String> {
    if source.at(at + 1) == Some('{') {
        let close = source.expression_end(at + 1, usize::MAX).ok_or_else(|| {
            format!(
                "Unterminated ${{...}} in string at position {}",
                source.pos(at)
            )
        })?;
        return Ok(Some((
            RawPart::Expression(source.slice(at + 2, close)),
            close + 1,
        )));
    }
    if !source.at(at + 1).is_some_and(is_ident_start) {
        return Ok(None);
    }
    let mut end = at + 1;
    while source.at(end).is_some_and(is_ident_part) {
        end += 1;
    }
    Ok(Some((RawPart::Variable(source.slice(at + 1, end)), end)))
}

fn read_double_quoted(source: &Source, start: usize) -> Result<(Vec<RawPart>, usize), String> {
    let mut parts = Vec::new();
    let mut text = String::new();
    let mut index = start + 1;
    while index < source.len() && source.chars[index] != '"' {
        let ch = source.chars[index];
        if ch == '\\'
            && let Some(next) = source.at(index + 1)
        {
            text.push(match next {
                'n' => '\n',
                't' => '\t',
                other => other,
            });
            index += 2;
            continue;
        }
        let expansion = if ch == '$' {
            read_expansion(source, index)?
        } else {
            None
        };
        let Some((part, end)) = expansion else {
            text.push(ch);
            index += 1;
            continue;
        };
        if !text.is_empty() {
            parts.push(RawPart::Text(std::mem::take(&mut text)));
        }
        parts.push(part);
        index = end;
    }
    if index >= source.len() {
        return Err(format!(
            "Unterminated string literal at position {}",
            source.pos(start)
        ));
    }
    if !text.is_empty() {
        parts.push(RawPart::Text(text));
    }
    Ok((parts, index + 1))
}

fn operator(first: char, second: Option<char>) -> Option<(Kind, usize)> {
    let two = match (first, second) {
        ('=', Some('=')) => Some(Kind::Eq),
        ('!', Some('=')) => Some(Kind::Neq),
        ('>', Some('=')) => Some(Kind::Gte),
        ('<', Some('=')) => Some(Kind::Lte),
        ('&', Some('&')) => Some(Kind::And),
        ('|', Some('|')) => Some(Kind::Or),
        _ => None,
    };
    if let Some(kind) = two {
        return Some((kind, 2));
    }
    let one = match first {
        '{' => Kind::LBrace,
        '}' => Kind::RBrace,
        '[' => Kind::LBracket,
        ']' => Kind::RBracket,
        '(' => Kind::LParen,
        ')' => Kind::RParen,
        ':' => Kind::Colon,
        '.' => Kind::Dot,
        ',' => Kind::Comma,
        '>' => Kind::Gt,
        '<' => Kind::Lt,
        '!' => Kind::Not,
        '+' => Kind::Plus,
        '-' => Kind::Minus,
        '*' => Kind::Star,
        '/' => Kind::Slash,
        '%' => Kind::Percent,
        '?' => Kind::Question,
        _ => return None,
    };
    Some((one, 1))
}

pub(crate) fn tokenize(text: &str) -> Result<Vec<Token>, String> {
    let source = Source::new(text);
    let mut tokens = Vec::new();
    let mut index = 0;
    let n = source.len();
    let token = |kind, value: String, at: usize| Token {
        kind,
        value,
        pos: source.pos(at),
        parts: Vec::new(),
    };

    while index < n {
        let ch = source.chars[index];
        match ch {
            '\n' => {
                tokens.push(token(Kind::Newline, "\n".to_owned(), index));
                index += 1;
            }
            '\r' | ' ' | '\t' => index += 1,
            '/' if source.at(index + 1) == Some('/') => {
                while index < n && source.chars[index] != '\n' {
                    index += 1;
                }
            }
            '\'' => {
                let (value, end) = read_single_quoted(&source, index)?;
                tokens.push(token(Kind::Str, value, index));
                index = end;
            }
            '"' => {
                let (parts, end) = read_double_quoted(&source, index)?;
                let text: Option<String> = parts
                    .iter()
                    .map(|part| match part {
                        RawPart::Text(text) => Some(text.as_str()),
                        _ => None,
                    })
                    .collect();
                if let Some(value) = text {
                    tokens.push(token(Kind::Str, value, index));
                } else {
                    let mut template = token(Kind::Template, source.slice(index, end), index);
                    template.parts = parts;
                    tokens.push(template);
                }
                index = end;
            }
            '0'..='9' => {
                let mut end = index;
                while source.at(end).is_some_and(|c| c.is_ascii_digit()) {
                    end += 1;
                }
                if source.at(end) == Some('.')
                    && source.at(end + 1).is_some_and(|c| c.is_ascii_digit())
                {
                    end += 1;
                    while source.at(end).is_some_and(|c| c.is_ascii_digit()) {
                        end += 1;
                    }
                }
                tokens.push(token(Kind::Number, source.slice(index, end), index));
                index = end;
            }
            _ if is_ident_start(ch) => {
                let mut end = index;
                while source.at(end).is_some_and(is_ident_part) {
                    end += 1;
                }
                let word = source.slice(index, end);
                let kind = if word == "true" || word == "false" {
                    Kind::Boolean
                } else {
                    Kind::Ident
                };
                tokens.push(token(kind, word, index));
                index = end;
            }
            _ => {
                let (kind, width) = operator(ch, source.at(index + 1)).ok_or_else(|| {
                    format!(
                        "Unexpected character '{ch}' at position {}",
                        source.pos(index)
                    )
                })?;
                tokens.push(token(kind, source.slice(index, index + width), index));
                index += width;
            }
        }
    }

    tokens.push(token(Kind::Eof, String::new(), n));
    Ok(tokens)
}

#[cfg(test)]
impl Kind {
    const ALL: [Self; 31] = [
        Self::Number,
        Self::Str,
        Self::Boolean,
        Self::Ident,
        Self::LBrace,
        Self::RBrace,
        Self::LBracket,
        Self::RBracket,
        Self::LParen,
        Self::RParen,
        Self::Colon,
        Self::Dot,
        Self::Comma,
        Self::Newline,
        Self::Eq,
        Self::Neq,
        Self::Gte,
        Self::Lte,
        Self::Gt,
        Self::Lt,
        Self::And,
        Self::Or,
        Self::Not,
        Self::Plus,
        Self::Minus,
        Self::Star,
        Self::Slash,
        Self::Percent,
        Self::Question,
        Self::Template,
        Self::Eof,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str) -> Vec<Kind> {
        tokenize(text)
            .expect("tokens")
            .into_iter()
            .map(|token| token.kind)
            .collect()
    }

    #[test]
    fn tokenizes_operators_literals_and_comments() {
        assert_eq!(
            kinds(
                "a == b != c >= d <= e && f || !g > h < i + - * / % ? : . , ( ) [ ] { } // note\n"
            ),
            vec![
                Kind::Ident,
                Kind::Eq,
                Kind::Ident,
                Kind::Neq,
                Kind::Ident,
                Kind::Gte,
                Kind::Ident,
                Kind::Lte,
                Kind::Ident,
                Kind::And,
                Kind::Ident,
                Kind::Or,
                Kind::Not,
                Kind::Ident,
                Kind::Gt,
                Kind::Ident,
                Kind::Lt,
                Kind::Ident,
                Kind::Plus,
                Kind::Minus,
                Kind::Star,
                Kind::Slash,
                Kind::Percent,
                Kind::Question,
                Kind::Colon,
                Kind::Dot,
                Kind::Comma,
                Kind::LParen,
                Kind::RParen,
                Kind::LBracket,
                Kind::RBracket,
                Kind::LBrace,
                Kind::RBrace,
                Kind::Newline,
                Kind::Eof
            ]
        );
        let tokens = tokenize("12.5 3. true 'it\\'s \\n' \"a\\n\\$b\"\r\t").expect("tokens");
        assert_eq!(tokens[0].value, "12.5");
        assert_eq!(tokens[1].value, "3");
        assert_eq!(tokens[2].kind, Kind::Dot);
        assert_eq!(tokens[3].kind, Kind::Boolean);
        assert_eq!(tokens[4].value, "it's \\n");
        assert_eq!(tokens[5].value, "a\n$b");
        assert!(Kind::ALL.iter().all(|kind| !kind.name().is_empty()));
    }

    #[test]
    fn reads_templates() {
        assert_eq!(
            tokenize(r#""a\tb\nc\q""#).expect("plain")[0].value,
            "a\tb\ncq"
        );
        let tokens = tokenize(r#""Hi $name, ${a + "}"}!$ $1""#).expect("tokens");
        assert_eq!(tokens[0].kind, Kind::Template);
        assert_eq!(
            tokens[0].parts,
            vec![
                RawPart::Text("Hi ".to_owned()),
                RawPart::Variable("name".to_owned()),
                RawPart::Text(", ".to_owned()),
                RawPart::Expression(r#"a + "}""#.to_owned()),
                RawPart::Text("!$ $1".to_owned()),
            ]
        );
    }

    #[test]
    fn reports_lexer_errors_with_utf16_positions() {
        assert_eq!(
            tokenize("'😀' #").unwrap_err(),
            "Unexpected character '#' at position 5"
        );
        assert_eq!(
            tokenize("x 'open").unwrap_err(),
            "Unterminated string literal at position 2"
        );
        assert_eq!(
            tokenize("\"open").unwrap_err(),
            "Unterminated string literal at position 0"
        );
        assert_eq!(
            tokenize("\"${open\"").unwrap_err(),
            "Unterminated ${...} in string at position 1"
        );
        let source = Source::new("{'}'}");
        assert_eq!(source.expression_end(0, 3), None);
        assert_eq!(source.expression_end(0, usize::MAX), Some(4));
    }
}
