use std::cmp::Ordering;

#[derive(Debug, PartialEq, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, PartialEq, Clone)]
pub enum TokenKind {
    Eof,
    Def,
    Extern,
    Identifier(String),
    Number(f64),
    Operator(String),
    RParen,
    LParen,
    Comma,
    Semicolon,
    LBrace,
    RBrace,
}

#[derive(PartialEq, Clone, Debug, Eq, Copy)]
pub enum OperatorKind {
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    NotEq,
    LessThan,
    LessThanEq,
    GreaterThan,
    GreaterThanEq,
}

impl OperatorKind {
    pub fn precedence(&self) -> usize {
        match self {
            OperatorKind::Mul | OperatorKind::Div => 40,
            OperatorKind::Add | OperatorKind::Sub => 30,
            OperatorKind::Eq
            | OperatorKind::NotEq
            | OperatorKind::LessThan
            | OperatorKind::LessThanEq
            | OperatorKind::GreaterThan
            | OperatorKind::GreaterThanEq => 10,
        }
    }

    pub fn from_str(s: &str) -> Result<OperatorKind, String> {
        match s {
            "+" => Ok(OperatorKind::Add),
            "-" => Ok(OperatorKind::Sub),
            "*" => Ok(OperatorKind::Mul),
            "/" => Ok(OperatorKind::Div),
            "==" => Ok(OperatorKind::Eq),
            "!=" => Ok(OperatorKind::NotEq),
            "<" => Ok(OperatorKind::LessThan),
            "<=" => Ok(OperatorKind::LessThanEq),
            ">" => Ok(OperatorKind::GreaterThan),
            ">=" => Ok(OperatorKind::GreaterThanEq),
            _ => Err(format!("Unsupported operator: {}", s)),
        }
    }
}

impl PartialOrd for OperatorKind {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.precedence().cmp(&other.precedence()))
    }
}

impl Ord for OperatorKind {
    fn cmp(&self, other: &Self) -> Ordering {
        self.partial_cmp(other).unwrap()
    }
}
