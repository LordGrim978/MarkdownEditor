use std::{
    fs::File,
    io::{BufRead, BufReader, Read},
};
use thiserror::Error;
use tracing::{Level, event};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
enum Token {
    Text(String),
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
    GreaterThan,
    LeftBracket,
    RightBracket,
    LeftParen,
    RightParen,
    Exclamation,
    Pipe,
    Backslash,
}
#[derive(Debug, Error)]
pub enum LexerError {
    #[error("Reading File from Disk failed")]
    ReadingFileError(#[from] std::io::Error),
}

struct Lexer {
    to_lex_string: String,
}

impl Lexer {
    fn new(path: &str) -> Result<Self, LexerError> {
        let file = File::open(path)?;
        let mut buf_reader = BufReader::new(file);
        let mut contents = String::new();
        buf_reader.read_to_string(&mut contents)?;
        event!(Level::INFO, "Read file into Memory");
        Ok(Self {
            to_lex_string: contents,
        })
    }
    fn new_from_str(string: String) -> Self {
        Self {
            to_lex_string: string,
        }
    }
    fn match_char(next_char: char) -> Token {
        match next_char {
            ' ' => Token::WhiteSpace,
            '\n' => Token::NewLine,
            '\t' => Token::Indent,
            '*' => Token::Asterisk,
            '_' => Token::Underscore,
            '#' => Token::Hash,
            '\'' => Token::Backtick,
            '~' => Token::Tilde,
            '-' => Token::Dash,
            '+' => Token::Plus,
            '>' => Token::GreaterThan,
            '[' => Token::LeftBracket,
            ']' => Token::RightBracket,
            '(' => Token::LeftParen,
            ')' => Token::RightParen,
            '!' => Token::Exclamation,
            '|' => Token::Pipe,
            '\\' => Token::Backslash,
            _ => Token::Text(next_char.to_string()),
        }
    }

    fn lex_file(self) -> Vec<Token> {
        let mut lexed_file: Vec<Token> = Vec::with_capacity(2 << 6);

        let lines = self.to_lex_string.lines();
        for line in lines {
            for char in line.chars() {
                let token = Lexer::match_char(char);

                if let Token::Text(string) = &token
                    && let Some(token_vec) = lexed_file.last()
                {
                    let token_deref = token_vec.clone();
                    if let Token::Text(mut str_vec) = token_deref {
                        str_vec.push_str(string);
                    } else {
                        lexed_file.push(token);
                    }
                } else {
                    lexed_file.push(token);
                }
            }
        }

        lexed_file
    }
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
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
                Token::Text(String::from("A")),
                Token::WhiteSpace,
                Token::Text(String::from("A"))
            ]
        );
    }
    #[test]
    fn test_pipe() {
        assert_eq!(
            lex_string("| ||"),
            vec![Token::Pipe, Token::WhiteSpace, Token::Pipe, Token::Pipe,]
        );
    }
    #[test]
    fn test_asterisk() {
        assert_eq!(
            lex_string("* **"),
            vec![
                Token::Asterisk,
                Token::WhiteSpace,
                Token::Asterisk,
                Token::Asterisk,
            ]
        );
    }
    #[test]
    fn test_underscore() {
        assert_eq!(
            lex_string("_ __"),
            vec![
                Token::Underscore,
                Token::WhiteSpace,
                Token::Underscore,
                Token::Underscore,
            ]
        );
    }
    #[test]
    fn test_hash() {
        assert_eq!(
            lex_string(" ##"),
            vec![Token::WhiteSpace, Token::Hash, Token::Hash,]
        );
    }
    #[test]
    fn test_backtick() {
        assert_eq!(
            lex_string(" ''"),
            vec![Token::WhiteSpace, Token::Backtick, Token::Backtick,]
        );
    }
    #[test]
    fn test_tilde() {
        assert_eq!(
            lex_string(" ~~"),
            vec![Token::WhiteSpace, Token::Tilde, Token::Backtick,]
        );
    }
}
