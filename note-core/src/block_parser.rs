use std::{collections::HashSet, vec};

use crate::lexer::{Token, TokenKind};

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub struct ByteSpan {
    start: usize,
    end: usize,
}

impl ByteSpan {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }
}
impl From<Token> for ByteSpan {
    fn from(value: Token) -> Self {
        Self {
            start: value.start,
            end: value.end,
        }
    }
}
impl From<&[Token]> for ByteSpan {
    fn from(value: &[Token]) -> Self {
        if let Some(token_first) = value.first() {
            Self {
                start: token_first.start,
                end: value.last().unwrap().end,
            }
        } else {
            Self::new(0, 0)
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
#[repr(u8)]
pub enum HeadingDepth {
    H1,
    H2,
    H3,
    H4,
    H5,
    H6,
}

impl HeadingDepth {
    fn from_usize(number_hash: usize) -> Option<HeadingDepth> {
        match number_hash {
            1 => Some(HeadingDepth::H1),
            2 => Some(HeadingDepth::H2),
            3 => Some(HeadingDepth::H3),
            4 => Some(HeadingDepth::H4),
            5 => Some(HeadingDepth::H5),
            6 => Some(HeadingDepth::H6),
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

impl Block {
    fn new_leaf(kind: LeafBlockTypes, byte_span: ByteSpan, text: String) -> Block {
        Block::Leaf(LeafBlock {
            kind,
            byte_span,
            text,
            inline_info: vec![],
        })
    }
    fn get_byte_span(&self) -> &ByteSpan {
        if let Block::Leaf(b) = self {
            &b.byte_span
        } else if let Block::Container(b) = self {
            &b.byte_span
        } else {
            panic!("Should not be Possible")
        }
    }
    fn get_byte_span_mut(&mut self) -> &mut ByteSpan {
        if let Block::Leaf(b) = self {
            &mut b.byte_span
        } else if let Block::Container(b) = self {
            &mut b.byte_span
        } else {
            panic!("Should not be Possible")
        }
    }

    fn compare_type_and_kind(&self, other: &Block) -> bool {
        if let Block::Leaf(b) = self
            && let Block::Leaf(b2) = other
            && b.kind == b2.kind
        {
            true
        } else if let Block::Container(b) = self
            && let Block::Container(b2) = other
            && b.kind == b2.kind
        {
            true
        } else {
            false
        }
    }

    fn push_block(&mut self, block: Block) -> Result<(), ()> {
        if let Block::Container(container) = self {
            container.children.push(block);
            Ok(())
        } else {
            Err(())
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub struct ContainerBlock {
    pub kind: ContainerBlocksTypes,
    pub byte_span: ByteSpan,
    pub children: Vec<Block>,
}

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub enum LeafBlockTypes {
    Break,
    Code,
    IndentedCode,
    Heading(HeadingDepth),
    SetextHeading(HeadingDepth),
    Paragraph,
    ThematicBreak,
}

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub enum InCodeBlock {
    TildeBlock(usize),
    BackTickBlock(usize),
    None,
}

impl InCodeBlock {
    fn len_code_block(&self) -> usize {
        if let InCodeBlock::TildeBlock(len) = self {
            *len
        } else if let InCodeBlock::BackTickBlock(len) = self {
            *len
        } else {
            3
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub struct LeafBlock {
    pub kind: LeafBlockTypes,
    pub byte_span: ByteSpan,
    pub text: String,
    inline_info: Vec<ContainerBlock>,
}

impl std::fmt::Display for ContainerBlock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Type: {:?}, starts at: {}, ends at: {}",
            self.kind, self.byte_span.start, self.byte_span.end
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
#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub struct LeafNode {
    kind: LeafTypes,
    start: usize,
    end: usize,
}

pub struct Parser {
    pub ast: Block,
}

impl Default for Parser {
    fn default() -> Self {
        Self {
            ast: {
                Block::Container(ContainerBlock {
                    kind: ContainerBlocksTypes::Root,
                    byte_span: ByteSpan::new(0, usize::MAX),
                    children: vec![],
                })
            },
        }
    }
}

impl Parser {
    pub fn parse(&mut self, nodes: &[Token], reference_string_chars: &[char]) {
        let foudn_blocks = self.parse_block(nodes, reference_string_chars);

        for block in foudn_blocks {
            self.ast
                .push_block(block)
                .expect("Correct Parsing should not produce Errors");
        }
    }

    pub fn parse_block(&self, nodes: &[Token], reference_string_chars: &[char]) -> Vec<Block> {
        let mut in_code_block = InCodeBlock::None;

        let tokens_by_line = nodes.split(|token| token.kind == TokenKind::NewLine);
        let mut to_push_blocks: Vec<Block> = vec![];
        let mut container_tokens: Vec<Token> = vec![];
        let mut last_line: Option<&[Token]> = None;

        for (line, token) in tokens_by_line.enumerate() {
            if token.is_empty() {
                to_push_blocks.push(Block::new_leaf(
                    LeafBlockTypes::Break,
                    ByteSpan::new(0, 0),
                    String::new(),
                ));
                continue;
            }
            // ThematicBreaks ATX Headings, SetextHeadings can have spaces before them
            let first_token = token.first();
            let mut valid_first_token: Token = *first_token.unwrap();

            // Initial WhiteSpace gets Skipped if shorter than 4 Spaces
            if let Some(next_tok) = token.get(1)
                && valid_first_token.kind == TokenKind::WhiteSpace
                && valid_first_token.delta() <= 3
            {
                valid_first_token = *next_tok;
            }

            if let Some(last_line_tokens) = last_line
                && (last_line_tokens
                    .iter()
                    .filter(|tok| {
                        tok.kind != TokenKind::WhiteSpace || tok.kind != TokenKind::Indent
                    })
                    .collect::<Vec<_>>()
                    .is_empty())
            {
                self.push_end_container(
                    reference_string_chars,
                    &mut to_push_blocks,
                    &mut container_tokens,
                    ContainerBlocksTypes::Blockquote,
                );
            }

            match valid_first_token.kind {
                TokenKind::Hash => {
                    if let Some(block) = self.determine_heading(token, valid_first_token.delta()) {
                        to_push_blocks.push(block);
                    }
                }
                TokenKind::Equal => {
                    //Setext Heading by Underlining a line with
                    if let Some(block) =
                        self.is_setext(token, valid_first_token, TokenKind::Equal, HeadingDepth::H1)
                    {
                        to_push_blocks.push(block);
                    };
                }
                TokenKind::GreaterThan => {
                    let mut cleaned_line: Vec<Token> = token.to_vec();
                    if valid_first_token.delta() == 1 {
                        cleaned_line.remove(0);
                    } else {
                        cleaned_line[0].start += 1;
                    }
                    cleaned_line.push(Token {
                        kind: TokenKind::NewLine,
                        start: 0,
                        end: 0,
                    });
                    container_tokens.append(&mut cleaned_line);
                }
                TokenKind::Backtick | TokenKind::Tilde => {
                    //TODO: check for Language after backtick
                    if valid_first_token.delta() >= in_code_block.len_code_block() {
                        to_push_blocks.push(Block::new_leaf(
                            LeafBlockTypes::Code,
                            ByteSpan::from(valid_first_token),
                            String::new(),
                        ));
                        determine_entrance_exit_of_code_block(
                            &mut in_code_block,
                            valid_first_token.kind,
                            valid_first_token.delta(),
                        );
                    }
                }
                TokenKind::Text => {
                    if !self.is_ordered_list(reference_string_chars, valid_first_token) {
                        self.combine_or_push_block(
                            &mut to_push_blocks,
                            Block::new_leaf(
                                LeafBlockTypes::Paragraph,
                                ByteSpan::from(token),
                                String::new(),
                            ),
                        );
                    } else {
                        todo!("Ordered List")
                    }
                }
                TokenKind::Dash | TokenKind::Plus | TokenKind::Asterisk => {
                    let mut is_list = false;
                    if valid_first_token.delta() == 1 {
                        //Onordered List Checking
                        let next = token.get(1);
                        if let Some(next_token) = next
                            && next_token.kind == TokenKind::WhiteSpace
                            && (next_token.delta()) <= 3
                        {
                            let indent = self.determine_indent(token);
                            let child_lines = self.determine_list_lines(nodes, indent, line);
                            to_push_blocks.push(Block::Container(ContainerBlock {
                                kind: ContainerBlocksTypes::ListUnordered,
                                byte_span: ByteSpan::from(valid_first_token),
                                children: self.parse_block(&child_lines, reference_string_chars),
                            }));
                            is_list = true;
                        }
                    }
                    if !is_list {
                        if let Some(block) = self.is_setext(
                            token,
                            valid_first_token,
                            TokenKind::Dash,
                            HeadingDepth::H2,
                        ) {
                            to_push_blocks.push(block);
                        } else if let Some(block) = self.is_valid_thematic_break_block(token) {
                            to_push_blocks.push(block);
                        }
                    }
                }
                TokenKind::Underscore => {
                    if let Some(block) = self.is_valid_thematic_break_block(token) {
                        to_push_blocks.push(block);
                    }
                }
                TokenKind::Pipe => {
                    //TODO: Tables
                }
                TokenKind::WhiteSpace | TokenKind::Indent => {
                    if let Some(Block::Leaf(b)) = to_push_blocks.last()
                        && !(b.kind == LeafBlockTypes::Paragraph)
                        && ((valid_first_token.delta() >= 4
                            && valid_first_token.kind == TokenKind::WhiteSpace)
                            || valid_first_token.kind == TokenKind::Indent)
                    {
                        to_push_blocks.push(Block::new_leaf(
                            LeafBlockTypes::IndentedCode,
                            ByteSpan::from(valid_first_token),
                            String::new(),
                        ));
                    } else if let Some(Block::Leaf(b)) = to_push_blocks.last()
                        && (b.kind == LeafBlockTypes::Paragraph)
                    {
                        self.combine_or_push_block(
                            &mut to_push_blocks,
                            Block::Leaf(LeafBlock {
                                kind: LeafBlockTypes::Paragraph,
                                byte_span: ByteSpan::from(token),
                                text: String::new(),
                                inline_info: vec![],
                            }),
                        );
                    }
                }
                TokenKind::LeftBracket
                | TokenKind::NewLine
                | TokenKind::Exclamation
                | TokenKind::Backslash
                | TokenKind::RightBracket
                | TokenKind::LeftParen
                | TokenKind::RightParen => {}
            };
            last_line = Some(token);
        }
        self.push_end_container(
            reference_string_chars,
            &mut to_push_blocks,
            &mut container_tokens,
            ContainerBlocksTypes::Blockquote,
        );
        to_push_blocks
    }

    fn determine_indent(&self, line: &[Token]) -> usize {
        let mut indent = 0;
        for token in line {
            if token.kind != TokenKind::WhiteSpace || token.kind == TokenKind::Indent {
                return indent;
            }
            let delta = token.end - token.start + 1;
            if token.kind == TokenKind::WhiteSpace {
                indent += delta * 4;
            } else {
                indent += delta;
            }
        }
        indent
    }
    fn determine_list_lines(
        &self,
        tokens: &[Token],
        start_indent: usize,
        start_line: usize,
    ) -> Vec<Token> {
        let lines: Vec<Vec<Token>> = tokens
            .split(|tok| tok.kind == TokenKind::NewLine)
            .map(|tok| Into::<Vec<Token>>::into(tok))
            .collect();
        let remianing_lines = lines.iter().skip(start_line);
        let lines_until_indent: Vec<Vec<Token>> = remianing_lines
            .take_while(|line| self.determine_indent(line) >= start_indent)
            .map(|tok| tok.clone())
            .collect();
        let mut lines_merged = Vec::with_capacity(lines_until_indent.len() * 5);
        for mut lines in lines_until_indent {
            lines_merged.append(&mut lines);
            lines_merged.push(Token::new(TokenKind::NewLine, 0, 0));
        }

        lines_merged
    }

    fn is_ordered_list(&self, reference_string_chars: &[char], valid_first_token: Token) -> bool {
        let text = &reference_string_chars[valid_first_token.start..=valid_first_token.end];
        fn is_number_last_removed(str_slice: &[char]) -> bool {
            let mut str: String = str_slice.iter().collect();
            str.remove(str.len() - 1);
            let parsed: bool = str.parse::<i32>().is_ok();
            parsed
        }
        let last: Option<char> = text.last().cloned();
        (Some('.') == last || Some(')') == last) && is_number_last_removed(text)
    }

    fn push_end_container(
        &self,
        reference_string_chars: &[char],
        to_push_blocks: &mut Vec<Block>,
        container_tokens: &mut Vec<Token>,
        container_type: ContainerBlocksTypes,
    ) {
        if container_tokens.is_empty() {
            return;
        }
        to_push_blocks.push(Block::Container(ContainerBlock {
            kind: container_type,
            byte_span: ByteSpan::from(&container_tokens[..]),
            children: self.parse_block(container_tokens, reference_string_chars),
        }));
        container_tokens.clear();
    }

    fn is_setext(
        &self,
        token: &[Token],
        valid_first_token: Token,
        to_check_kind: TokenKind,
        heading_depth: HeadingDepth,
    ) -> Option<Block> {
        if token.iter().map(|tok| tok.kind).all(|t| t == to_check_kind) && !token.is_empty() {
            Some(Block::new_leaf(
                LeafBlockTypes::SetextHeading(heading_depth),
                ByteSpan::from(valid_first_token),
                String::new(),
            ))
        } else {
            None
        }
    }

    fn combine_or_push_block(&self, to_push_blocks: &mut Vec<Block>, block: Block) {
        if let Some(last_block) = to_push_blocks.last()
            && block.compare_type_and_kind(last_block)
        {
            let mut last = to_push_blocks.pop().unwrap();
            let span = last.get_byte_span_mut();
            span.end = block.get_byte_span().end;
            to_push_blocks.push(last);
        } else {
            to_push_blocks.push(block);
        }
    }
    fn is_valid_thematic_break_block(&self, token: &[Token]) -> Option<Block> {
        let valid_thematic_break = self.is_thematic_break(token);
        if valid_thematic_break {
            Some(Block::new_leaf(
                LeafBlockTypes::ThematicBreak,
                ByteSpan::from(token),
                String::new(),
            ))
        } else {
            None
        }
    }

    fn is_thematic_break(&self, token: &[Token]) -> bool {
        let first = token.first();
        //A thematic_break may start with up to 3 Spaces
        if let Some(first_token) = first
            && first_token.kind == TokenKind::WhiteSpace
            && (first_token.end - first_token.start) > 3
        {
            return false;
        }
        let mut count = 0;
        let mut seen_tokens = HashSet::new();
        for tokens in token {
            if tokens.kind == TokenKind::WhiteSpace || tokens.kind == TokenKind::Indent {
                continue;
            }
            if tokens.kind == TokenKind::Asterisk
                || tokens.kind == TokenKind::Dash
                || tokens.kind == TokenKind::Underscore
            {
                seen_tokens.insert(tokens.kind);
                count += tokens.end - tokens.start + 1;
            } else {
                return false;
            }
        }
        if seen_tokens.len() != 1 || count < 3 {
            return false;
        }

        true
    }

    fn determine_heading(&self, token: &[Token], delta: usize) -> Option<Block> {
        // ATX Heading are 1 to 6 # followed by Spaces, Indents or NewLine
        if delta <= 6
            && (token.get(1).is_some_and(|second_token| {
                second_token.kind == TokenKind::WhiteSpace || second_token.kind == TokenKind::Indent
            }) || token.get(1).is_none())
        {
            Some(Block::new_leaf(
                LeafBlockTypes::Heading(
                    HeadingDepth::from_usize(delta).expect("Validated heading before this"),
                ),
                ByteSpan::from(token),
                String::new(),
            ))
        } else {
            None
        }
    }
}

fn determine_entrance_exit_of_code_block(
    in_code_block: &mut InCodeBlock,
    valid_first_token: TokenKind,
    delta: usize,
) {
    if *in_code_block == InCodeBlock::None {
        if valid_first_token == TokenKind::Tilde {
            *in_code_block = InCodeBlock::TildeBlock(delta)
        } else {
            *in_code_block = InCodeBlock::BackTickBlock(delta)
        }
    } else {
        if let InCodeBlock::TildeBlock(_) = in_code_block
            && valid_first_token == TokenKind::Tilde
        {
            *in_code_block = InCodeBlock::None
        }
        if let InCodeBlock::BackTickBlock(_) = in_code_block
            && valid_first_token == TokenKind::Backtick
        {
            *in_code_block = InCodeBlock::None
        }
    }
}
