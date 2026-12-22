use std::{cell::RefCell, vec};

use crate::Lexer::{Token, TokenKind};

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
#[repr(u8)]
pub enum HeadingDepth {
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
pub enum ContainerBlocksTypes {
    Root,
    Blockquote,
    ListOrdered,
    ListUnordered,
    ListItem,
}
#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub enum Block {
    Leaf(LeafBlock),
    Container(ContainerBlock),
}

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub struct ContainerBlock {
    pub kind: ContainerBlocksTypes,
    pub line_start: usize,
    pub line_end: usize,
    leaf_blocks: Vec<Block>,
}

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub enum LeafBlockTypes {
    Break,
    Code,
    IndentedCode,
    Heading(HeadingDepth),
    SetextHeading,
    Paragraph,
    ThematicBreak,
}

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub struct LeafBlock {
    pub kind: LeafBlockTypes,
    pub character_start: usize,
    pub character_end: usize,
    pub text: String,
    inline_info: Vec<ContainerBlock>,
}

impl std::fmt::Display for ContainerBlock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Type: {:?}, starts at: {}, ends at: {}",
            self.kind, self.line_start, self.line_end
        )
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub enum LeafTypes {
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
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Ast {
    pub ast: Block,
}
#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub struct LeafNode {
    kind: LeafTypes,
    start: usize,
    end: usize,
}

pub struct Parser {
    pub ast: Ast,
}

impl Parser {
    pub fn new() -> Self {
        Self {
            ast: Ast {
                ast: Block::Container(ContainerBlock {
                    kind: ContainerBlocksTypes::Root,
                    line_start: 0,
                    line_end: usize::MAX,
                    leaf_blocks: vec![],
                }),
            },
        }
    }
    pub fn parse_block(&mut self, nodes: &[Token], reference_string_chars: &[char]) {
        let mut in_code_block = false;
        let mut last_line_empty = false;
        let tokens_by_line = nodes.split(|token| token.kind == TokenKind::NewLine);

        for (line_count, token) in tokens_by_line.enumerate() {
            if token.is_empty() {
                self.extend_or_close_block(line_count, BlockTypes::Break);
                continue;
            }

            let first_token = token.first();
            if first_token.is_none() {
                last_line_empty = true;
                continue;
            }
            let valid_first_token: Token = *first_token.unwrap();
            let delta = valid_first_token.end - valid_first_token.start + 1;

            if in_code_block
                && valid_first_token.kind != TokenKind::Backtick
                && valid_first_token.kind != TokenKind::Tilde
            {
                continue;
            }
            match valid_first_token.kind {
                TokenKind::Hash => {
                    self.determine_heading(line_count, token, delta);
                }
                TokenKind::Equal => {
                    //Setext Heading by Underlining a line with
                    if token.iter().map(|tok| tok.kind).all(TokenKind::is_equal)
                        && !token.is_empty()
                    {
                        self.extend_or_close_block(line_count, BlockTypes::SetextHeading);
                    }
                }
                TokenKind::GreaterThan => {
                    //TODO: Blockquote Continuations
                    self.extend_or_close_block(line_count, BlockTypes::Blockquote)
                }
                TokenKind::Indent => {
                    self.extend_or_close_block(line_count, BlockTypes::IndentedCode)
                }
                TokenKind::Backtick | TokenKind::Tilde => {
                    //TODO: check for Language after backtick
                    //TODO: Seperate Tilde and Backtick into Seperate things as one cant end the other
                    if delta >= 3 {
                        self.extend_or_close_block(line_count, BlockTypes::Code);
                        in_code_block = !in_code_block;
                    }
                }
                TokenKind::Text => {
                    if !self.check_for_ordered_list(
                        reference_string_chars,
                        line_count,
                        valid_first_token,
                    ) {
                        self.extend_or_close_block(line_count, BlockTypes::Paragraph);
                    }
                }
                TokenKind::Dash | TokenKind::Plus | TokenKind::Asterisk => {
                    if delta == 1 {
                        //Onredered List Chekcing
                        let next = token.get(1);
                        if let Some(next_token) = next
                            && next_token.kind == TokenKind::WhiteSpace
                            && (next_token.end - next_token.start) == 0
                        {
                            self.extend_or_close_block(line_count, BlockTypes::ListUnordered);
                        }
                    } else {
                        self.thematic_break(line_count, token, delta);
                    }
                }
                TokenKind::Underscore => {
                    self.thematic_break(line_count, token, delta);
                }
                TokenKind::Pipe => {
                    //TODO: Tables
                }
                TokenKind::WhiteSpace => {
                    //TODO: Indented Code
                }
                TokenKind::LeftBracket
                | TokenKind::NewLine
                | TokenKind::Exclamation
                | TokenKind::Backslash
                | TokenKind::RightBracket
                | TokenKind::LeftParen
                | TokenKind::RightParen => {}
            };
        }
    }
    fn last_block(&self) -> BlockTypes {
        let last = self.ast.children.last();
        if let Some(last_block) = last {
            last_block.borrow().node.kind.clone()
        } else {
            BlockTypes::Break
        }
    }

    fn check_for_ordered_list(
        &mut self,
        reference_string_chars: &[char],
        line_count: usize,
        valid_first_token: Token,
    ) -> bool {
        let text = &reference_string_chars[valid_first_token.start..=valid_first_token.end];
        fn is_number_last_removed(str_slice: &[char]) -> bool {
            let mut str: String = str_slice.iter().collect();
            str.remove(str.len() - 1);
            let parsed: bool = str.parse::<i32>().is_ok();
            parsed
        }
        let last: Option<char> = text.last().cloned();
        if (Some('.') == last || Some(')') == last) && is_number_last_removed(text) {
            self.extend_or_close_block(line_count, BlockTypes::ListOrdered);
            true
        } else {
            false
        }
    }

    fn thematic_break(&mut self, line_count: usize, token: &[Token], delta: usize) {
        if token.len() == 1
            && (token[0].kind == TokenKind::Dash
                || token[0].kind == TokenKind::Asterisk
                || token[0].kind == TokenKind::Underscore)
            && delta >= 3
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
                    HeadingDepth::from_usize(delta).expect("Should not be More than 6 Hash"),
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

        parser.parse_block(&lexer_ouput, &string.chars().collect::<Vec<_>>()[..]);

        parser.ast
    }

    #[test]
    fn parse_code_block() {
        let ast = parser_string("```\n Nothing \n```");

        println!("{:?}", ast);

        assert_eq!(2, 1)
    }
    #[test]
    fn parse_blockquote() {
        let ast = parser_string("> This is some text \n This Continues \n\n Now no BlockQuote");

        println!("{:?}", ast);

        assert_eq!(2, 1)
    }
    #[test]
    fn parse_headings() {
        let ast = parser_string(
            "# Heading 1 \n## Heading 2 \n### Heading 3 \n### Heading 4 \n##### Heading 5 \n###### Heading 6 \n",
        );

        println!("{:?}", ast);

        assert_eq!(2, 1)
    }
    #[test]
    fn parse_lists() {
        let ast = parser_string(
            "- List Item 1 \n- List Item 2 \n1. Oredered List 1 \n2. Oredered List 2",
        );

        println!("{:?}", ast);

        assert_eq!(2, 1)
    }
}
