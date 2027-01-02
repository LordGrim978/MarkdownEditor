use std::{
    fs::File,
    io::{BufReader, Read},
};
use thiserror::Error;
use tracing::{Level, event};

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
pub enum TokenKind {
    Text,
    WhiteSpace,
    NewLine,
    Indent,
    Asterisk,
    Underscore,
    Hash,
    Backtick,
    Tilde,
    Dash,
    Plus,
    Equal,
    GreaterThan,
    LeftBracket,
    RightBracket,
    LeftParen,
    RightParen,
    Exclamation,
    Pipe,
    Backslash,
}

impl TokenKind {
    pub fn is_equal(self) -> bool {
        self == TokenKind::Equal
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Token {
    pub kind: TokenKind,
    pub start: usize,
    pub end: usize,
}

impl Token {
    pub fn new(kind: TokenKind, start: usize, end: usize) -> Self {
        Self { kind, start, end }
    }
    pub fn delta(&self) -> usize {
        self.end - self.start + 1
    }
}

#[derive(Debug, Error)]
pub enum LexerError {
    #[error("Reading File from Disk failed")]
    ReadingFileError(#[from] std::io::Error),
}

pub struct Lexer {
    to_lex_string: String,
}

impl Lexer {
    pub fn new(path: &str) -> Result<Self, LexerError> {
        let file = File::open(path)?;
        let mut buf_reader = BufReader::new(file);
        let mut contents = String::new();
        buf_reader.read_to_string(&mut contents)?;
        event!(Level::INFO, "Read file into Memory");
        Ok(Self {
            to_lex_string: contents,
        })
    }
    pub fn new_from_str(string: String) -> Self {
        Self {
            to_lex_string: string,
        }
    }
    fn match_char(next_char: char) -> TokenKind {
        match next_char {
            ' ' => TokenKind::WhiteSpace,
            '\n' => TokenKind::NewLine,
            '\t' => TokenKind::Indent,
            '*' => TokenKind::Asterisk,
            '_' => TokenKind::Underscore,
            '#' => TokenKind::Hash,
            '`' => TokenKind::Backtick,
            '~' => TokenKind::Tilde,
            '-' => TokenKind::Dash,
            '+' => TokenKind::Plus,
            '=' => TokenKind::Equal,
            '>' => TokenKind::GreaterThan,
            '[' => TokenKind::LeftBracket,
            ']' => TokenKind::RightBracket,
            '(' => TokenKind::LeftParen,
            ')' => TokenKind::RightParen,
            '!' => TokenKind::Exclamation,
            '|' => TokenKind::Pipe,
            '\\' => TokenKind::Backslash,
            _ => TokenKind::Text,
        }
    }

    pub fn lex_file(self) -> Vec<Token> {
        let mut lexed_file: Vec<Token> = Vec::with_capacity(2 << 6);

        let chars = self.to_lex_string.chars().enumerate();
        for (index, char) in chars {
            let token = Lexer::match_char(char);

            let last = lexed_file.last_mut();
            if let Some(inner) = last
                && inner.kind == token
                && token != TokenKind::NewLine
            {
                inner.end += 1;
            } else {
                lexed_file.push(Token {
                    kind: token,
                    start: index,
                    end: index,
                });
            }
        }

        lexed_file
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lex_string(to_test_str: &str) -> Vec<Token> {
        let lexer = Lexer::new_from_str(String::from(to_test_str));

        lexer.lex_file()
    }

    #[test]
    fn test_space() {
        assert_eq!(
            lex_string("A A"),
            vec![
                Token::new(TokenKind::Text, 0, 0),
                Token::new(TokenKind::WhiteSpace, 1, 1),
                Token::new(TokenKind::Text, 2, 2),
            ]
        );
    }
    #[test]
    fn test_pipe() {
        assert_eq!(
            lex_string("| ||"),
            vec![
                Token::new(TokenKind::Pipe, 0, 0),
                Token::new(TokenKind::WhiteSpace, 1, 1),
                Token::new(TokenKind::Pipe, 2, 3),
            ]
        );
    }
    #[test]
    fn test_asterisk() {
        assert_eq!(
            lex_string("* **"),
            vec![
                Token::new(TokenKind::Asterisk, 0, 0),
                Token::new(TokenKind::WhiteSpace, 1, 1),
                Token::new(TokenKind::Asterisk, 2, 3),
            ]
        );
    }
    #[test]
    fn test_underscore() {
        assert_eq!(
            lex_string("_ __"),
            vec![
                Token::new(TokenKind::Underscore, 0, 0),
                Token::new(TokenKind::WhiteSpace, 1, 1),
                Token::new(TokenKind::Underscore, 2, 3),
            ]
        );
    }
    #[test]
    fn test_hash() {
        assert_eq!(
            lex_string(" ##"),
            vec![
                Token::new(TokenKind::WhiteSpace, 0, 0),
                Token::new(TokenKind::Hash, 1, 2),
            ]
        );
    }
    #[test]
    fn test_backtick() {
        assert_eq!(
            lex_string(" ``"),
            vec![
                Token::new(TokenKind::WhiteSpace, 0, 0),
                Token::new(TokenKind::Backtick, 1, 2),
            ]
        );
    }
    #[test]
    fn test_tilde() {
        assert_eq!(
            lex_string(" ~~"),
            vec![
                Token::new(TokenKind::WhiteSpace, 0, 0),
                Token::new(TokenKind::Tilde, 1, 2),
            ]
        );
    }
    #[test]
    fn test_newline() {
        assert_eq!(
            lex_string("\n\n"),
            vec![
                Token::new(TokenKind::NewLine, 0, 0),
                Token::new(TokenKind::NewLine, 1, 1),
            ]
        );
    }
    #[test]
    fn test_lorem_ipsum() {
        assert_eq!(
            lex_string("Lorem ipsum."),
            vec![
                Token {
                    kind: TokenKind::Text,
                    start: 0,
                    end: 4
                },
                Token {
                    kind: TokenKind::WhiteSpace,
                    start: 5,
                    end: 5
                },
                Token {
                    kind: TokenKind::Text,
                    start: 6,
                    end: 11
                }
            ]
        );
    }
}
