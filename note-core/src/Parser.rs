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
    List,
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
    fn parse(&mut self, nodes: &[Token]) {
        let mut opened_blocks = HashSet::new();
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
                    if delta <= 6
                        && token
                            .get(1)
                            .is_some_and(|second_token| second_token.kind == TokenKind::WhiteSpace)
                    {
                        self.extend_block(
                            line_count,
                            BlockTypes::Heading(
                                HeadingDepth::from_usize(delta)
                                    .expect("Should not have More than 6 Hash"),
                            ),
                        )
                    }
                }
                TokenKind::Equal => {
                    if token.iter().map(|tok| tok.kind).all(TokenKind::is_equal) && token.len() >= 2
                    {
                        self.extend_block(line_count, BlockTypes::SetextHeading);
                    }
                }
                TokenKind::GreaterThan => self.extend_block(line_count, BlockTypes::Blockquote),
                TokenKind::Indent => self.extend_block(line_count, BlockTypes::IndentedCode),
                TokenKind::Backtick => {
                    if delta >= 3 {
                        self.extend_block(line_count, BlockTypes::Code);
                    }
                }
                TokenKind::Dash => todo!(),
                TokenKind::Asterisk => todo!(),
                TokenKind::Underscore => todo!(),
                TokenKind::WhiteSpace => todo!(),
                TokenKind::Tilde => todo!(),
                TokenKind::Plus => todo!(),
                TokenKind::LeftBracket => todo!(),
                TokenKind::RightBracket => todo!(),
                TokenKind::LeftParen => todo!(),
                TokenKind::RightParen => todo!(),
                TokenKind::Pipe => todo!(),
                TokenKind::Backslash => todo!(),
                TokenKind::Exclamation => todo!(),
                TokenKind::Text => {}
                TokenKind::NewLine => todo!(),
            };
        }
    }

    fn extend_block(&mut self, line_count: usize, block_type: BlockTypes) {
        if let Some(last) = self.ast.children.last()
            && last.borrow().node.kind == block_type
        {
            last.borrow_mut().node.line_end = line_count;
        } else {
            self.ast.children.push(RefCell::new(BlockAst {
                node: Block {
                    kind: BlockTypes::Code,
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

        parser.parse(&lexer.lex_file());

        parser.ast
    }

    #[test]
    fn parse_code_block() {
        let ast = parser_string("```\n \n \n \n \n ```");

        println!("{:?}", ast);

        assert_eq!(2, 1)
    }
}
