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
    fn parser(&self, nodes: &Vec<Token>, token_range_low: usize, token_range_high: usize) {
        let split_by_lines = nodes.split(|token| token.kind == TokenKind::NewLine);

        let mut opened_blocks = HashSet::new();

        for line in split_by_lines {
            let line_tokens = line
                .iter()
                .map(|token| token.kind)
                .collect::<Vec<TokenKind>>();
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
            if line_tokens.starts_with(&[TokenKind::WhiteSpace]) {}
            if line_tokens.starts_with(&[TokenKind::Pipe]) {
                todo!("IMplement Checking for Table")
            }
            if line_tokens.starts_with(&[TokenKind::Hash]) {
                BlockTypes::Heading(HeadingDepth::HeadingDepth1);
            }
        }
    }
}
