use core::str;
use std::collections::HashSet;
use std::{cell::RefCell, vec};

use crate::Lexer::{Token, TokenKind};

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
enum HeadingDepth {
    HeadingDepth1,
    HeadingDepth2,
    HeadingDepth3,
    HeadingDepth4,
    HeadingDepth5,
    HeadingDepth6,
}

impl HeadingDepth {
    fn from_usize(number_hash: usize) -> Option<HeadingDepth> {
        match number_hash {
            1 => Some(HeadingDepth::HeadingDepth1),
            2 => Some(HeadingDepth::HeadingDepth2),
            3 => Some(HeadingDepth::HeadingDepth3),
            4 => Some(HeadingDepth::HeadingDepth4),
            5 => Some(HeadingDepth::HeadingDepth5),
            6 => Some(HeadingDepth::HeadingDepth6),
            _ => None,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
enum BlockTypes {
    Root,
    Blockquote,
    Break,
    Code,
    IndentedCode,
    Heading(HeadingDepth),
    SetextHeading,
    ListOrdered,
    ListUnordered,
    ListItem,
    Paragraph,
    ThematicBreak,
}
#[derive(Debug, PartialEq, Eq, Clone, Hash)]
struct Block {
    kind: BlockTypes,
    line_start: usize,
    line_end: usize,
    leaf_blocks: Vec<LeafBlock>,
}
#[derive(Debug, PartialEq, Eq, Clone, Hash)]
enum LeafTypes {
    Definition,
    Emphasis,
    Image,
    ImageReference,
    InlineCode,
    Link,
    LinkReference,
    Strong,
    Text,
}
#[derive(Debug, PartialEq, Eq, Clone, Hash)]
struct LeafBlock {
    kind: LeafTypes,
    start: usize,
    end: usize,
}

#[derive(Debug, PartialEq, Eq, Clone)]
struct BlockAst {
    node: Block,
    children: Vec<RefCell<BlockAst>>,
}

struct Parser {
    ast: BlockAst,
}

impl Parser {
    fn new() -> Self {
        Self {
            ast: BlockAst {
                node: Block {
                    kind: BlockTypes::Root,
                    line_start: 0,
                    line_end: usize::MAX,
                    leaf_blocks: vec![],
                },
                children: vec![],
            },
        }
    }
    fn parse_block(&mut self, nodes: &[Token], reference_string_chars: &[char]) {
        //let mut opened_blocks = HashSet::new();
        let mut last_line_empty = false;
        let tokens_by_line = nodes.split(|token| token.kind == TokenKind::NewLine);

        for (line_count, token) in tokens_by_line.enumerate() {
            let first_token = token.first();
            if first_token.is_none() {
                last_line_empty == true;
                continue;
            }
            let valid_first_token: Token = *first_token.unwrap();
            let delta = valid_first_token.end - valid_first_token.start + 1;

            match valid_first_token.kind {
                TokenKind::Hash => {
                    self.determine_heading(line_count, token, delta);
                }
                TokenKind::Equal => {
                    //Setext Heading by Underlining a line with
                    if token.iter().map(|tok| tok.kind).all(TokenKind::is_equal) && token.len() >= 1
                    {
                        self.extend_or_close_block(line_count, BlockTypes::SetextHeading);
                    }
                }
                TokenKind::GreaterThan => {
                    self.extend_or_close_block(line_count, BlockTypes::Blockquote)
                }
                TokenKind::Indent => {
                    self.extend_or_close_block(line_count, BlockTypes::IndentedCode)
                }
                TokenKind::Backtick | TokenKind::Tilde => {
                    //TODO: check for Language after backtick
                    if delta >= 3 {
                        self.extend_or_close_block(line_count, BlockTypes::Code);
                    }
                }
                TokenKind::Text => {
                    // Check for Ordered List
                    let text =
                        &reference_string_chars[valid_first_token.start..=valid_first_token.end];
                    fn is_number_last_removed(str_slice: &[char]) -> bool {
                        let mut str: String = str_slice.iter().collect();
                        str.remove(str.len());
                        let parsed: bool = str.parse::<i32>().is_ok();
                        parsed
                    }
                    let last: Option<char> = text.last().cloned();
                    if (Some('.') == last || Some(')') == last) && is_number_last_removed(text) {
                        self.extend_or_close_block(line_count, BlockTypes::ListOrdered);
                    }
                }
                TokenKind::Dash | TokenKind::Plus | TokenKind::Asterisk => {
                    if delta == 1 {
                        let next = token.get(1);
                        if let Some(next_token) = next
                            && next_token.kind == TokenKind::WhiteSpace
                            && (next_token.end - next_token.start) == 0
                        {
                            self.extend_or_close_block(line_count, BlockTypes::ListUnordered);
                        }
                    } else {
                        self.thematic_break(line_count, token);
                    }
                }
                TokenKind::Underscore => {
                    self.thematic_break(line_count, token);
                }
                TokenKind::Pipe => {
                    //TODO: Tables
                }
                TokenKind::WhiteSpace => {}
                TokenKind::NewLine => {}
                TokenKind::LeftBracket
                | TokenKind::Exclamation
                | TokenKind::Backslash
                | TokenKind::RightBracket
                | TokenKind::LeftParen
                | TokenKind::RightParen => {}
            };
        }
    }

    fn thematic_break(&mut self, line_count: usize, token: &[Token]) {
        if (token.iter().all(|token| token.kind == TokenKind::Dash)
            || token.iter().all(|token| token.kind == TokenKind::Asterisk)
            || token
                .iter()
                .all(|token| token.kind == TokenKind::Underscore))
            && token.len() >= 3
        {
            self.extend_or_close_block(line_count, BlockTypes::ThematicBreak);
        }
    }

    fn determine_heading(&mut self, line_count: usize, token: &[Token], delta: usize) {
        if delta <= 6
            && token
                .get(1)
                .is_some_and(|second_token| second_token.kind == TokenKind::WhiteSpace)
        {
            self.extend_or_close_block(
                line_count,
                BlockTypes::Heading(
                    HeadingDepth::from_usize(delta).expect("Should e More than 6 Hash"),
                ),
            )
        }
    }

    fn extend_or_close_block(&mut self, line_count: usize, block_type: BlockTypes) {
        if let Some(last) = self.ast.children.last()
            && last.borrow().node.kind == block_type
        {
            last.borrow_mut().node.line_end = line_count;
        } else {
            self.ast.children.push(RefCell::new(BlockAst {
                node: Block {
                    kind: block_type,
                    line_start: line_count,
                    line_end: line_count,
                    leaf_blocks: vec![],
                },
                children: vec![],
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parser_string(string: &str) -> BlockAst {
        let lexer = crate::Lexer::Lexer::new_from_str(string.to_string());

        let mut parser = Parser::new();
        let lexer_ouput = lexer.lex_file();
        println!("{:?}", lexer_ouput);

        parser.parse_block(&lexer_ouput, &string.chars().collect::<Vec<_>>()[..]);

        parser.ast
    }

    #[test]
    fn parse_code_block() {
        let ast = parser_string("```\n Nothing \n```");

        println!("{:?}", ast);

        assert_eq!(2, 1)
    }
}
