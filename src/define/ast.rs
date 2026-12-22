#[derive(Clone, Debug, PartialEq)]
pub(super) enum Segment {
    Prop(String),
    Index(f64),
    Key(String),
}

#[derive(Debug, PartialEq)]
pub(super) enum Part {
    Text(String),
    Variable(String),
    Expression(Expr),
}

#[derive(Debug, PartialEq)]
pub(super) enum Expr {
    Number(f64),
    Str(String),
    Bool(bool),
    Template(Vec<Part>),
    Array(Vec<Expr>),
    Object(Vec<(String, Expr)>),
    Reference {
        root: String,
        path: Vec<Segment>,
    },
    Not(Box<Expr>),
    Negate(Box<Expr>),
    Binary {
        op: &'static str,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Ternary {
        test: Box<Expr>,
        consequent: Box<Expr>,
        alternate: Box<Expr>,
    },
    Get {
        url: Box<Expr>,
        path: Box<Expr>,
    },
}
