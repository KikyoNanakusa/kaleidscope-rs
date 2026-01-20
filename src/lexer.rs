use crate::token::{Token, TokenKind};

pub struct Lexer {
    input: String,
    input_chars: Vec<char>,
    cursor: usize,
    current_char: char,
    line: usize,
    column: usize,
}

impl Lexer {
    pub fn new(input: String) -> Self {
        let mut lexer = Lexer {
            input: input.clone(),
            input_chars: input.chars().collect(),
            cursor: 0,
            current_char: '\0',
            line: 1,
            column: 0,
        };
        lexer.read_next_char();
        lexer
    }

    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        loop {
            let token = self.next_token();
            if token.kind == TokenKind::Eof {
                break;
            }
            tokens.push(token);
        }

        if tokens.last().is_none() || tokens.last().unwrap().kind != TokenKind::Eof {
            tokens.push(Token {
                kind: TokenKind::Eof,
                line: self.line,
                column: self.column,
            });
        }
        tokens
    }

    fn read_next_char(&mut self) {
        if self.cursor >= self.input_chars.len() {
            self.current_char = '\0';
        } else {
            self.current_char = *self.input_chars.get(self.cursor).expect("Unexpected EOF");
            self.cursor += 1;
            self.column += 1;
            if self.current_char == '\n' {
                self.line += 1;
                self.column = 0;
            }
        }
    }

    fn next_token(&mut self) -> Token {
        self.skip_trivia();

        match self.current_char {
            '\0' => self.make_token(TokenKind::Eof),
            '(' => self.single_char(TokenKind::LParen),
            ')' => self.single_char(TokenKind::RParen),
            ',' => self.single_char(TokenKind::Comma),
            ';' => self.single_char(TokenKind::Semicolon),
            '{' => self.single_char(TokenKind::LBrace),
            '}' => self.single_char(TokenKind::RBrace),
            'a'..='z' | 'A'..='Z' | '_' => self.identifier(),
            '0'..='9' => self.number(),
            c if Self::is_operator(c) => self.operator(),
            _ => panic!("Unexpected character: {}", self.current_char),
        }
    }

    fn skip_trivia(&mut self) {
        loop {
            while self.current_char.is_whitespace() {
                self.read_next_char();
            }
            if self.current_char != '#' {
                break;
            }
            self.skip_comment();
        }
    }

    fn skip_comment(&mut self) {
        while self.current_char != '\n' && self.current_char != '\0' {
            self.read_next_char();
        }
        if self.current_char == '\n' {
            self.read_next_char();
        }
    }

    fn single_char(&mut self, kind: TokenKind) -> Token {
        let token = self.make_token(kind);
        self.read_next_char();
        token
    }

    fn make_token(&self, kind: TokenKind) -> Token {
        Token {
            kind,
            line: self.line,
            column: self.column,
        }
    }

    fn operator(&mut self) -> Token {
        let start = self.cursor - 1;
        while Self::is_operator(self.current_char) {
            self.read_next_char();
        }
        let end = if self.current_char == '\0' {
            self.cursor
        } else {
            self.cursor - 1
        };
        let operator = self.input_chars[start..end].iter().collect::<String>();
        self.make_token(TokenKind::Operator(operator))
    }

    fn identifier(&mut self) -> Token {
        let start = self.cursor - 1; // -1 because we already read the first character
        while Self::is_alphanum(self.current_char) {
            self.read_next_char();
        }
        let end = if self.current_char == '\0' {
            self.cursor
        } else {
            self.cursor - 1
        };
        let identifier = self.input_chars[start..end].iter().collect::<String>();
        match identifier.as_str() {
            "def" => self.make_token(TokenKind::Def),
            "extern" => self.make_token(TokenKind::Extern),
            _ => self.make_token(TokenKind::Identifier(identifier.to_string())),
        }
    }

    fn number(&mut self) -> Token {
        let start = self.cursor - 1; // -1 because we already read the first character
        while Self::is_digit(self.current_char) || self.current_char == '.' {
            self.read_next_char();
        }
        let end = if self.current_char == '\0' {
            self.cursor
        } else {
            self.cursor - 1
        };
        let number = self.input_chars[start..end].iter().collect::<String>();
        self.make_token(TokenKind::Number(
            number.parse::<f64>().expect("Invalid number"),
        ))
    }

    fn peek_char(&self) -> char {
        if self.cursor >= self.input_chars.len() {
            '\0'
        } else {
            self.input_chars[self.cursor]
        }
    }

    fn is_operator(c: char) -> bool {
        match c {
            '+' | '-' | '*' | '/' | '%' | '=' | '<' | '>' | '!' | '&' | '|' => true,
            _ => false,
        }
    }

    fn is_digit(c: char) -> bool {
        match c {
            '0'..='9' => true,
            _ => false,
        }
    }

    fn is_alphanum(c: char) -> bool {
        match c {
            'a'..='z' | 'A'..='Z' | '_' | '0'..='9' => true,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lexer() {
        let input = "def add(a, b) a + b";
        let mut lexer = Lexer::new(input.to_string());
        let tokens = lexer.tokenize();
        let kinds: Vec<TokenKind> = tokens.into_iter().map(|token| token.kind).collect();
        assert_eq!(
            kinds,
            vec![
                TokenKind::Def,
                TokenKind::Identifier("add".to_string()),
                TokenKind::LParen,
                TokenKind::Identifier("a".to_string()),
                TokenKind::Comma,
                TokenKind::Identifier("b".to_string()),
                TokenKind::RParen,
                TokenKind::Identifier("a".to_string()),
                TokenKind::Operator("+".to_string()),
                TokenKind::Identifier("b".to_string()),
                TokenKind::Eof,
            ]
        );
    }
}
