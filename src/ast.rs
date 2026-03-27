use crate::token::OperatorKind;

#[derive(PartialEq, Debug)]
pub struct Program {
    pub top_level_exprs: Vec<TopLevelExpr>,
}

#[derive(PartialEq, Debug)]
pub enum TopLevelExpr {
    Definition(Function),
    External(Prototype),
    Expr(Expr),
    Semicolon,
    Eof,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Expr {
    Variable(String),
    Binary(BinaryExpr),
    Call(CallExpr),
    Number(f64),
}

#[derive(PartialEq, Debug)]
pub struct Prototype {
    pub name: String,
    pub args: Vec<String>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct BinaryExpr {
    pub operator: OperatorKind,
    pub lhs: Box<Expr>,
    pub rhs: Box<Expr>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct CallExpr {
    pub callee: String,
    pub args: Vec<Expr>,
}

#[derive(PartialEq, Debug)]
pub struct Function {
    pub prototype: Prototype,
    pub body: Expr,
}
