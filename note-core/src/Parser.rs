use std::collections::HashSet;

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
    Heading(HeadingDepth),
    List,
    ListItem,
    Paragraph,
    ThematicBreak,
}
struct Block {
    kind: BlockTypes,
    line_start: usize,
    line_end: usize,
    leaf_blocks: Vec<LeafBlock>,
}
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
struct LeafBlock {
    kind: LeafTypes,
    start: usize,
    end: usize,
}

struct BlockAst {
    node: Block,
    children: Vec<BlockAst>,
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
    fn parser(&mut self, nodes: &[Token]) {
        let split_by_lines = nodes.split(|token| token.kind == TokenKind::NewLine);

        let mut opened_blocks = HashSet::new();
        let mut last_line_empty = false;

        for (line_count, line) in split_by_lines.enumerate() {
            let mut line_tokens = line
                .iter()
                .map(|token| token.kind)
                .collect::<Vec<TokenKind>>();
            for _ in 0..3 {
                if line_tokens.first() == Some(&TokenKind::WhiteSpace) {
                    line_tokens.remove(0);
                }
            }
            if line_tokens.starts_with(&[
                TokenKind::Backtick,
                TokenKind::Backtick,
                TokenKind::Backtick,
            ]) {
                if opened_blocks.contains(&BlockTypes::Code) {
                    opened_blocks.clear();
                } else {
                    opened_blocks.insert(BlockTypes::Code);
                }
                continue;
            }
            if opened_blocks.contains(&BlockTypes::Code) {
                // In a code Block no new Block may Start
                continue;
            }
            if line_tokens.starts_with(&[TokenKind::GreaterThan]) {
                opened_blocks.insert(BlockTypes::Blockquote);
            }
            if line_tokens.starts_with(&[TokenKind::Equal]) {
                todo!("IMplement Checking for Setext Heading")
            }
            if line_tokens.starts_with(&[TokenKind::Dash]) {
                todo!(
                    "IMplement Checking for Setext Heading while Checking that it isnt a list and isnt a thematic break"
                )
            }
            for i in (0..6).rev() {
                let mut start = vec![TokenKind::Hash; (i + 1)];
                start.push(TokenKind::WhiteSpace);
                if line_tokens.starts_with(&start) {
                    self.ast.children.push(BlockAst {
                        node: Block {
                            kind: BlockTypes::Heading(
                                HeadingDepth::from_usize(1)
                                    .expect("Invalid Heading Found, somehow"),
                            ),
                            line_start: line_count,
                            line_end: line_count,
                            leaf_blocks: vec![],
                        },
                        children: vec![],
                    });
                    opened_blocks.clear();
                    break;
                }
            }
            if line_tokens.starts_with(&[TokenKind::WhiteSpace]) {}
            if line_tokens.starts_with(&[TokenKind::Pipe]) {
                todo!("IMplement Checking for Table")
            }

            last_line_empty = line_tokens.is_empty()
        }
    }
}
