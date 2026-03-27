use crate::{
    ast::{BinaryExpr, CallExpr, Expr, Function, Program, Prototype, TopLevelExpr},
    token::{OperatorKind, Token, TokenKind},
};

#[derive(Debug)]
pub struct Parser {
    tokens: Vec<Token>,
    cursor: usize,
    current_token: Token,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        let first_token = tokens
            .first()
            .unwrap_or(&Token {
                kind: TokenKind::Eof,
                line: 0,
                column: 0,
            })
            .clone();

        Parser {
            tokens,
            cursor: 0,
            current_token: first_token,
        }
    }

    pub fn parse(&mut self) -> Result<Program, String> {
        let mut top_level_exprs = Vec::new();
        loop {
            if self.cursor >= self.tokens.len() {
                return Ok(Program { top_level_exprs });
            }

            let top_level_expr = self.parse_top_level_expr()?;
            if top_level_expr == TopLevelExpr::Eof {
                break;
            }
            top_level_exprs.push(top_level_expr);
        }
        Ok(Program { top_level_exprs })
    }

    /// Consume the next token and return it
    fn next_token(&mut self) -> Result<Token, String> {
        if self.cursor >= self.tokens.len() {
            return Err(format!(
                "Token index out of bounds. Cursor: {}. Current token: {:?}",
                self.cursor, self.current_token
            ));
        }
        let token = self.tokens[self.cursor].clone();
        self.current_token = token.clone();
        self.cursor += 1;
        Ok(token)
    }

    /// NumberExpr := Number
    fn parse_number_expr(&mut self) -> Result<Expr, String> {
        let number = self.expect_number()?;
        Ok(Expr::Number(number))
    }

    /// ParenExpr := '(' Expr ')'
    fn parse_paren_expr(&mut self) -> Result<Expr, String> {
        self.expect_token(TokenKind::LParen)?;
        let expr = self.parse_expr()?;
        self.expect_token(TokenKind::RParen)?;
        Ok(expr)
    }

    /// IdentifierExpr := Identifier | Identifier '(' (Expr,)* ')'
    fn parse_identifier_expr(&mut self) -> Result<Expr, String> {
        let identifier = self.expect_identifier()?;

        if self.peek_token()?.kind != TokenKind::LParen {
            return Ok(Expr::Variable(identifier));
        }

        // Identifier '(' (Expr,)* ')'

        self.expect_token(TokenKind::LParen)?; // Eat '('

        // Identifier(), Zero Arguments Call Expr
        if self.peek_token()?.kind == TokenKind::RParen {
            self.expect_token(TokenKind::RParen)?;
            return Ok(Expr::Call(CallExpr {
                callee: identifier,
                args: Vec::new(),
            }));
        }

        // Identifier(a, ...), Multiple Arguments Call Expr
        let mut args = Vec::new();
        loop {
            let arg = self.parse_expr()?;
            args.push(arg);
            if self.peek_token()?.kind == TokenKind::RParen {
                self.expect_token(TokenKind::RParen)?;
                return Ok(Expr::Call(CallExpr {
                    callee: identifier,
                    args,
                }));
            }
            match self.expect_token(TokenKind::Comma) {
                Ok(_) => (),
                Err(_) => {
                    return Err(format!(
                        "Expected ')' or ',' after argument, got {:?} at line {} column {}",
                        self.peek_token()?,
                        self.peek_token()?.line,
                        self.peek_token()?.column
                    ));
                }
            }
        }
    }

    /// PrimaryExpr := IdentifierExpr | NumberExpr | ParenExpr
    fn parse_primary(&mut self) -> Result<Expr, String> {
        match self.peek_token()?.kind {
            TokenKind::Identifier(_) => self.parse_identifier_expr(),
            TokenKind::Number(_) => self.parse_number_expr(),
            TokenKind::LParen => self.parse_paren_expr(),
            _ => {
                let peeked_token = self.peek_token()?;
                Err(format!(
                    "Expected identifier, number, or '(', got {:?} at line {} column {}",
                    peeked_token.kind, peeked_token.line, peeked_token.column
                ))
            }
        }
    }

    /// BinOpExpr := ( BinOp PrimaryExpr )*
    fn parse_binop_rhs(&mut self, lhs: Expr, expr_precedence: usize) -> Result<Expr, String> {
        let mut lhs = lhs;
        loop {
            if let TokenKind::Operator(operator) = self.peek_token()?.kind {
                let operator_kind = OperatorKind::from_str(&operator)?;
                let operator_precedence = operator_kind.precedence();
                if operator_precedence < expr_precedence {
                    return Ok(lhs);
                }
                self.next_token()?; // Eat operator
                let mut rhs = self.parse_primary()?;

                // Check if there is another operator with higher precedence
                if let TokenKind::Operator(operator) = self.peek_token()?.kind {
                    let next_operator_kind = OperatorKind::from_str(&operator)?;
                    let next_operator_precedence = next_operator_kind.precedence();
                    if operator_precedence < next_operator_precedence {
                        rhs = self.parse_binop_rhs(rhs, operator_precedence + 1)?;
                    }
                }

                // Merge lhs and rhs
                lhs = Expr::Binary(BinaryExpr {
                    operator: operator_kind,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                });
            } else {
                return Ok(lhs);
            }
        }
    }

    /// Expr := PrimaryExpr BinOpExpr
    fn parse_expr(&mut self) -> Result<Expr, String> {
        let lhs = self.parse_primary()?;
        self.parse_binop_rhs(lhs, 0)
    }

    /// Prototype := identifier '(' (identifier,)* ')'
    fn parse_prototype(&mut self) -> Result<Prototype, String> {
        let function_name = self.expect_identifier()?;
        self.expect_token(TokenKind::LParen)?;
        let mut args = Vec::new();

        // Identifier '(' ')' - Zero Arguments Prototype
        if self.peek_token()?.kind == TokenKind::RParen {
            self.expect_token(TokenKind::RParen)?;
            return Ok(Prototype {
                name: function_name,
                args,
            });
        }

        args.push(self.expect_identifier()?);

        loop {
            match self.peek_token()?.kind {
                TokenKind::Comma => {
                    self.expect_token(TokenKind::Comma)?;
                    args.push(self.expect_identifier()?);
                }
                TokenKind::RParen => {
                    self.expect_token(TokenKind::RParen)?;
                    return Ok(Prototype {
                        name: function_name,
                        args,
                    });
                }
                _ => {
                    return Err(format!(
                        "Expected ',' or ')' after argument, got {:?} at line {} column {}",
                        self.peek_token()?.kind,
                        self.peek_token()?.line,
                        self.peek_token()?.column
                    ));
                }
            }
        }
    }

    /// Definition := 'def' Prototype Expr
    fn parse_definition(&mut self) -> Result<Function, String> {
        self.expect_token(TokenKind::Def)?;
        let prototype = self.parse_prototype()?;
        let body = self.parse_expr()?;
        Ok(Function { prototype, body })
    }

    /// External := 'extern' Prototype
    fn parse_external(&mut self) -> Result<Prototype, String> {
        self.expect_token(TokenKind::Extern)?;
        let prototype = self.parse_prototype()?;
        Ok(prototype)
    }

    /// TopLevelExpr := Definition | External | Expr | ';' | EOF
    fn parse_top_level_expr(&mut self) -> Result<TopLevelExpr, String> {
        match self.peek_token()?.kind {
            TokenKind::Def => Ok(TopLevelExpr::Definition(self.parse_definition()?)),
            TokenKind::Extern => Ok(TopLevelExpr::External(self.parse_external()?)),
            TokenKind::Semicolon => {
                self.next_token()?; // Eat ';'
                Ok(TopLevelExpr::Semicolon)
            }
            TokenKind::Eof => {
                self.next_token()?; // Eat EOF
                Ok(TopLevelExpr::Eof)
            }
            _ => Ok(TopLevelExpr::Expr(self.parse_expr()?)),
        }
    }

    /// Consume the next token and check if it matches the expected kind
    fn expect_token(&mut self, expected_kind: TokenKind) -> Result<Token, String> {
        let token = self.next_token()?;
        if token.kind != expected_kind {
            return Err(format!(
                "Expected {:?}, got {:?}",
                expected_kind, token.kind
            ));
        }
        Ok(token)
    }

    fn expect_number(&mut self) -> Result<f64, String> {
        let token = self.next_token()?;
        if let TokenKind::Number(number) = token.kind {
            Ok(number)
        } else {
            Err(format!(
                "Expected number, got {:?} at line {} column {}",
                token, token.line, token.column
            ))
        }
    }

    /// Consume the next token and check if it matches the identifier token kind
    fn expect_identifier(&mut self) -> Result<String, String> {
        let token = self.next_token()?;
        if let TokenKind::Identifier(identifier) = token.kind {
            Ok(identifier)
        } else {
            Err(format!(
                "Expected identifier, got {:?} at line {} column {}",
                token, token.line, token.column
            ))
        }
    }

    fn peek_token(&self) -> Result<Token, String> {
        if self.cursor >= self.tokens.len() {
            return Err(format!(
                "Token index out of bounds. Cursor: {}. Current token: {:?}",
                self.cursor, self.current_token
            ));
        }
        Ok(self.tokens[self.cursor].clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;

    fn parse_input(input: &str) -> Result<Program, String> {
        let mut lexer = Lexer::new(input.to_string());
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        parser.parse()
    }

    #[test]
    fn parse_empty_returns_empty() {
        let result = parse_input("").expect("parse failed");
        assert!(result.top_level_exprs.is_empty());
    }

    #[test]
    fn parse_semicolons() {
        let result = parse_input(";;").expect("parse failed");
        assert_eq!(
            result,
            Program {
                top_level_exprs: vec![TopLevelExpr::Semicolon, TopLevelExpr::Semicolon]
            }
        );
    }

    #[test]
    fn parse_definition_expr() {
        let result = parse_input("def add(a, b) a + b").expect("parse failed");
        assert_eq!(
            result,
            Program {
                top_level_exprs: vec![TopLevelExpr::Definition(Function {
                    prototype: Prototype {
                        name: "add".to_string(),
                        args: vec!["a".to_string(), "b".to_string()],
                    },
                    body: Expr::Binary(BinaryExpr {
                        operator: OperatorKind::Add,
                        lhs: Box::new(Expr::Variable("a".to_string())),
                        rhs: Box::new(Expr::Variable("b".to_string())),
                    }),
                })]
            }
        );
    }

    #[test]
    fn parse_call_with_args() {
        let result = parse_input("foo(1, 2+3)").expect("parse failed");
        assert_eq!(
            result,
            Program {
                top_level_exprs: vec![TopLevelExpr::Expr(Expr::Call(CallExpr {
                    callee: "foo".to_string(),
                    args: vec![
                        Expr::Number(1.0),
                        Expr::Binary(BinaryExpr {
                            operator: OperatorKind::Add,
                            lhs: Box::new(Expr::Number(2.0)),
                            rhs: Box::new(Expr::Number(3.0)),
                        }),
                    ],
                }))]
            }
        );
    }

    #[test]
    fn parse_operator_precedence() {
        let result = parse_input("1 + 2 * 3").expect("parse failed");
        assert_eq!(
            result,
            Program {
                top_level_exprs: vec![TopLevelExpr::Expr(Expr::Binary(BinaryExpr {
                    operator: OperatorKind::Add,
                    lhs: Box::new(Expr::Number(1.0)),
                    rhs: Box::new(Expr::Binary(BinaryExpr {
                        operator: OperatorKind::Mul,
                        lhs: Box::new(Expr::Number(2.0)),
                        rhs: Box::new(Expr::Number(3.0)),
                    })),
                }))]
            }
        );
    }
}
