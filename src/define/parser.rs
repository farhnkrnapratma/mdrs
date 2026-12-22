use super::ast::{Expr, Part, Segment};
use super::lexer::{Kind, RawPart, Token, tokenize};

pub(crate) struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

fn describe(token: &Token) -> &str {
    if token.value.is_empty() {
        token.kind.name()
    } else {
        &token.value
    }
}

fn number(text: &str) -> f64 {
    text.parse().expect("the lexer only emits decimal numbers")
}

impl Parser {
    pub(crate) fn new(source: &str) -> Result<Self, String> {
        Ok(Self {
            tokens: tokenize(source)?,
            pos: 0,
        })
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn check(&self, kind: Kind) -> bool {
        self.peek().kind == kind
    }

    fn advance(&mut self) -> &Token {
        self.pos += 1;
        &self.tokens[self.pos - 1]
    }

    fn take(&mut self) -> Token {
        let slot = &mut self.tokens[self.pos];
        let token = Token {
            kind: slot.kind,
            value: std::mem::take(&mut slot.value),
            pos: slot.pos,
            parts: std::mem::take(&mut slot.parts),
        };
        self.pos += 1;
        token
    }

    fn unexpected(&self) -> String {
        let token = self.peek();
        format!(
            "Unexpected token '{}' at position {}",
            describe(token),
            token.pos
        )
    }

    fn expect(&mut self, kind: Kind, message: &str) -> Result<Token, String> {
        if self.check(kind) {
            return Ok(self.take());
        }
        let token = self.peek();
        Err(format!(
            "{message} (got '{}' at position {})",
            describe(token),
            token.pos
        ))
    }

    fn skip_separators(&mut self) {
        while self.check(Kind::Comma) || self.check(Kind::Newline) {
            self.advance();
        }
    }

    pub(crate) fn define_block(&mut self) -> Result<Vec<(String, Expr)>, String> {
        self.skip_separators();
        let mut assignments = Vec::new();
        while !self.check(Kind::Eof) {
            let key = self.expect(Kind::Ident, "Expected a variable name")?.value;
            self.expect(Kind::Colon, &format!("Expected ':' after '{key}'"))?;
            assignments.push((key, self.expression()?));
            self.skip_separators();
        }
        Ok(assignments)
    }

    pub(crate) fn complete(source: &str) -> Result<Expr, String> {
        let mut parser = Self::new(source)?;
        let expr = parser.expression()?;
        if !parser.check(Kind::Eof) {
            return Err(parser.unexpected());
        }
        Ok(expr)
    }

    fn expression(&mut self) -> Result<Expr, String> {
        let test = self.binary(0)?;
        if !self.check(Kind::Question) {
            return Ok(test);
        }
        self.advance();
        let consequent = self.expression()?;
        self.expect(Kind::Colon, "Expected ':' in a ternary expression")?;
        let alternate = self.expression()?;
        Ok(Expr::Ternary {
            test: Box::new(test),
            consequent: Box::new(consequent),
            alternate: Box::new(alternate),
        })
    }

    fn operator(kind: Kind, level: usize) -> Option<&'static str> {
        let op = match (level, kind) {
            (0, Kind::Or) => "||",
            (1, Kind::And) => "&&",
            (2, Kind::Eq) => "==",
            (2, Kind::Neq) => "!=",
            (3, Kind::Gt) => ">",
            (3, Kind::Lt) => "<",
            (3, Kind::Gte) => ">=",
            (3, Kind::Lte) => "<=",
            (4, Kind::Plus) => "+",
            (4, Kind::Minus) => "-",
            (5, Kind::Star) => "*",
            (5, Kind::Slash) => "/",
            (5, Kind::Percent) => "%",
            _ => return None,
        };
        Some(op)
    }

    fn binary(&mut self, level: usize) -> Result<Expr, String> {
        if level == 6 {
            return self.unary();
        }
        let mut left = self.binary(level + 1)?;
        while let Some(op) = Self::operator(self.peek().kind, level) {
            self.advance();
            let right = self.binary(level + 1)?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<Expr, String> {
        if self.check(Kind::Not) {
            self.advance();
            return Ok(Expr::Not(Box::new(self.unary()?)));
        }
        if self.check(Kind::Minus) {
            self.advance();
            return Ok(Expr::Negate(Box::new(self.unary()?)));
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<Expr, String> {
        match self.peek().kind {
            Kind::Number => Ok(Expr::Number(number(&self.take().value))),
            Kind::Str => Ok(Expr::Str(self.take().value)),
            Kind::Template => {
                let token = self.take();
                Self::template(token.parts)
            }
            Kind::Boolean => Ok(Expr::Bool(self.take().value == "true")),
            Kind::LBracket => self.array(),
            Kind::LBrace => self.object(),
            Kind::LParen => {
                self.advance();
                let expr = self.expression()?;
                self.expect(Kind::RParen, "Expected ')'")?;
                Ok(expr)
            }
            Kind::Ident if self.tokens[self.pos + 1].kind == Kind::LParen => self.call(),
            Kind::Ident => self.reference(),
            _ => Err(self.unexpected()),
        }
    }

    fn call(&mut self) -> Result<Expr, String> {
        let name = self.take().value;
        if name != "get" {
            return Err(format!("Unknown function '{name}' (supported: get)"));
        }
        self.advance();
        let url = self.expression()?;
        self.expect(Kind::Comma, "Expected ',' between the get() arguments")?;
        let path = self.expression()?;
        self.expect(Kind::RParen, "Expected ')' after the get() arguments")?;
        Ok(Expr::Get {
            url: Box::new(url),
            path: Box::new(path),
        })
    }

    fn template(parts: Vec<RawPart>) -> Result<Expr, String> {
        let parts = parts
            .into_iter()
            .map(|part| {
                Ok(match part {
                    RawPart::Text(text) => Part::Text(text),
                    RawPart::Variable(name) => Part::Variable(name),
                    RawPart::Expression(source) => Part::Expression(Self::complete(&source)?),
                })
            })
            .collect::<Result<_, String>>()?;
        Ok(Expr::Template(parts))
    }

    fn array(&mut self) -> Result<Expr, String> {
        self.advance();
        self.skip_separators();
        let mut items = Vec::new();
        while !self.check(Kind::RBracket) {
            items.push(self.expression()?);
            self.skip_separators();
        }
        self.advance();
        Ok(Expr::Array(items))
    }

    fn object(&mut self) -> Result<Expr, String> {
        self.advance();
        self.skip_separators();
        let mut entries = Vec::new();
        while !self.check(Kind::RBrace) {
            let key = self.expect(Kind::Ident, "Expected an object key")?.value;
            self.expect(Kind::Colon, &format!("Expected ':' after '{key}'"))?;
            entries.push((key, self.expression()?));
            self.skip_separators();
        }
        self.advance();
        Ok(Expr::Object(entries))
    }

    fn reference(&mut self) -> Result<Expr, String> {
        let root = self.take().value;
        let mut path = Vec::new();
        loop {
            if self.check(Kind::Dot) {
                self.advance();
                let name = self
                    .expect(Kind::Ident, "Expected a property name after .")?
                    .value;
                path.push(Segment::Prop(name));
            } else if self.check(Kind::LBracket) {
                self.advance();
                let segment = match self.peek().kind {
                    Kind::Number => Segment::Index(number(&self.take().value)),
                    Kind::Str => Segment::Key(self.take().value),
                    _ => {
                        return Err(format!(
                            "Expected a number or string inside [...] at position {}",
                            self.peek().pos
                        ));
                    }
                };
                path.push(segment);
                self.expect(Kind::RBracket, "Expected ']'")?;
            } else {
                return Ok(Expr::Reference { root, path });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn error(source: &str) -> String {
        Parser::complete(source).unwrap_err()
    }

    #[test]
    fn parses_precedence_and_literals() {
        let reference = |name: &str| Expr::Reference {
            root: name.to_owned(),
            path: Vec::new(),
        };
        let binary = |op, left, right| Expr::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
        };
        let sum = binary(
            "+",
            Expr::Number(1.0),
            binary(
                "*",
                Expr::Number(2.0),
                Expr::Negate(Box::new(Expr::Number(3.0))),
            ),
        );
        let test = binary(
            "||",
            Expr::Not(Box::new(reference("a"))),
            binary("&&", reference("b"), binary("==", reference("c"), sum)),
        );
        assert_eq!(
            Parser::complete("!a || b && c == 1 + 2 * -3 ? [1, 2] : { k: 'v' }").expect("expr"),
            Expr::Ternary {
                test: Box::new(test),
                consequent: Box::new(Expr::Array(vec![Expr::Number(1.0), Expr::Number(2.0)])),
                alternate: Box::new(Expr::Object(vec![(
                    "k".to_owned(),
                    Expr::Str("v".to_owned())
                )])),
            }
        );
        assert_eq!(
            Parser::complete("x.y[0]['z']").expect("reference"),
            Expr::Reference {
                root: "x".to_owned(),
                path: vec![
                    Segment::Prop("y".to_owned()),
                    Segment::Index(0.0),
                    Segment::Key("z".to_owned())
                ]
            }
        );
        assert!(matches!(
            Parser::complete("(get('https://a.example', '.b'))").expect("get"),
            Expr::Get { .. }
        ));
        assert!(matches!(
            Parser::complete("\"$a ${b} c\"").expect("template"),
            Expr::Template(parts) if parts.len() == 4
        ));
        assert_eq!(Parser::complete("true").expect("bool"), Expr::Bool(true));
        let block = Parser::new("\n a: 1,\n b: c ? d : e\n")
            .expect("parser")
            .define_block();
        assert_eq!(block.expect("block").len(), 2);
    }

    #[test]
    fn reports_parse_errors_like_typescript() {
        assert_eq!(error("1 2"), "Unexpected token '2' at position 2");
        assert_eq!(error(""), "Unexpected token 'EOF' at position 0");
        assert_eq!(error("(1"), "Expected ')' (got 'EOF' at position 2)");
        assert_eq!(
            error("a ? b"),
            "Expected ':' in a ternary expression (got 'EOF' at position 5)"
        );
        assert_eq!(error("max(1)"), "Unknown function 'max' (supported: get)");
        assert_eq!(
            error("get('a')"),
            "Expected ',' between the get() arguments (got ')' at position 7)"
        );
        assert_eq!(
            error("get('a', 'b'"),
            "Expected ')' after the get() arguments (got 'EOF' at position 12)"
        );
        assert_eq!(
            error("{ 1: 2 }"),
            "Expected an object key (got '1' at position 2)"
        );
        assert_eq!(
            error("{ a 2 }"),
            "Expected ':' after 'a' (got '2' at position 4)"
        );
        assert_eq!(
            error("a."),
            "Expected a property name after . (got 'EOF' at position 2)"
        );
        assert_eq!(
            error("a[b]"),
            "Expected a number or string inside [...] at position 2"
        );
        assert_eq!(error("a[1"), "Expected ']' (got 'EOF' at position 3)");
        assert_eq!(error("\"${)}\""), "Unexpected token ')' at position 0");
        assert_eq!(error("'x"), "Unterminated string literal at position 0");
        assert_eq!(
            Parser::new("1: 2")
                .expect("parser")
                .define_block()
                .unwrap_err(),
            "Expected a variable name (got '1' at position 0)"
        );
        assert_eq!(
            Parser::new("a 2")
                .expect("parser")
                .define_block()
                .unwrap_err(),
            "Expected ':' after 'a' (got '2' at position 2)"
        );
        assert_eq!(
            Parser::new("a:\n")
                .expect("parser")
                .define_block()
                .unwrap_err(),
            "Unexpected token '\n' at position 2"
        );
    }
}
