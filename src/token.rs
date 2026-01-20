#[derive(Debug, PartialEq)]
pub struct Token {
    pub kind: TokenKind, 
    pub line: usize, 
    pub column: usize, 
}

#[derive(Debug, PartialEq)]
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
