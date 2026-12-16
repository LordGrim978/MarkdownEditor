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
}
enum InlineTypes {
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
struct InlineBlock {
    kind: InlineTypes,
    start: usize,
    end: usize,
}

struct BlockAst {
    node: Block,
    children: Vec<BlockAst>,
}

struct Parser {}

impl Parser {
    fn parser(&self, nodes: &Vec<Token>) {
        let root = BlockAst {
            node: Block {
                kind: BlockTypes::Root,
                line_start: 0,
                line_end: usize::MAX,
            },
            children: vec![],
        };

        let split_by_lines = nodes.split(|token| token.kind == TokenKind::NewLine);
        let mut opened_blocks = HashSet::new();

        for line in split_by_lines {
            if let Some(first_token) = line.get(0) {
                match first_token.kind {
                    TokenKind::Hash => BlockTypes::Heading(HeadingDepth::HeadingDepth1),
                    TokenKind::Backtick => {
                        self.open_close_block(&mut opened_blocks, BlockTypes::Code)
                    }
                    TokenKind::Equal => {
                        todo!("IMplement Checking for Setext Heading")
                    }
                    TokenKind::Dash => {
                        todo!(
                            "IMplement Checking for Setext Heading while Checking that it isnt a list and isnt a thematic break"
                        )
                    }
                    TokenKind::WhiteSpace => {
                        todo!("IMplement Checking for indentet Code Block")
                    }
                    TokenKind::Pipe => {
                        todo!("IMplement Checking for Table")
                    }
                    TokenKind::GreaterThan => {
                        self.open_close_block(&mut opened_blocks, BlockTypes::Blockquote)
                    }
                    _ => BlockTypes::Paragraph,
                };
            }
        }
    }
    fn open_close_block(
        &self,
        opened_blocks: &mut HashSet<BlockTypes>,
        block_to_check: BlockTypes,
    ) -> BlockTypes {
        if opened_blocks.contains(&block_to_check) {
            opened_blocks.remove(&block_to_check);
            BlockTypes::Paragraph
        } else {
            opened_blocks.insert(block_to_check.clone());
            block_to_check
        }
    }
}
