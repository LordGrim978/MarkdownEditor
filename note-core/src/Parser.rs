use std::{cell::RefCell, collections::HashSet, ops::DerefMut, rc::Rc, vec};

use crate::Lexer::{Token, TokenKind};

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

impl Block {
    fn new_leaf(kind: LeafBlockTypes, byte_span: ByteSpan, text: String) -> Block {
        Block::Leaf(LeafBlock {
            kind,
            byte_span,
            text,
            inline_info: vec![],
        })
    }

    fn push_block(&mut self, block: Block) -> Result<(), ()> {
        if let Block::Container(container) = self {
            container.leaf_blocks.push(block);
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

impl Parser {
    pub fn new() -> Self {
        Self {
            ast: {
                Block::Container(ContainerBlock {
                    kind: ContainerBlocksTypes::Root,
                    byte_span: ByteSpan::new(0, usize::MAX),
                    leaf_blocks: vec![],
                })
            },
        }
    }
    pub fn parse(&mut self, nodes: &[Token], reference_string_chars: &[char]) {
        self.parse_block(
            RefCell::new(self.ast.clone()),
            nodes,
            reference_string_chars,
        );
    }

    pub fn parse_block(
        &self,
        parent_block: RefCell<Block>,
        nodes: &[Token],
        reference_string_chars: &[char],
    ) {
        let mut in_code_block = InCodeBlock::None;
        let mut last_line_empty = false;

        let mut currently_open_block: Option<Block> = None;
        let tokens_by_line = nodes.split(|token| token.kind == TokenKind::NewLine);

        for (line_count, token) in tokens_by_line.enumerate() {
            if token.is_empty() {
                self.push_multiline_block(parent_block, &currently_open_block);
                parent_block.borrow_mut().push_block(Block::new_leaf(
                    LeafBlockTypes::Break,
                    ByteSpan::new(0, 0),
                    String::new(),
                ));

                continue;
            }
            // ThematicBreaks ATX Headings, SetextHeadings can have spaces before them

            let first_token = token.first();
            if first_token.is_none() {
                last_line_empty = true;
                continue;
            }
            let valid_first_token: Token = *first_token.unwrap();
            let delta = valid_first_token.end - valid_first_token.start + 1;

            if in_code_block != InCodeBlock::None
                && valid_first_token.kind != TokenKind::Backtick
                && valid_first_token.kind != TokenKind::Tilde
            {
                continue;
            }
            match valid_first_token.kind {
                TokenKind::Hash => {
                    self.determine_heading(parent_block, token, delta);
                }
                TokenKind::Equal => {
                    //Setext Heading by Underlining a line with
                    if token.iter().map(|tok| tok.kind).all(TokenKind::is_equal)
                        && !token.is_empty()
                    {
                        parent_block.borrow_mut().push_block(Block::new_leaf(
                            LeafBlockTypes::SetextHeading,
                            ByteSpan::new(0, 0),
                            String::new(),
                        ));
                    }
                }
                TokenKind::GreaterThan => {
                    //TODO: Blockquote Continuations
                }
                TokenKind::Backtick | TokenKind::Tilde => {
                    //TODO: check for Language after backtick
                    //TODO: Seperate Tilde and Backtick into Seperate things as one cant end the other
                    if delta >= in_code_block.len_code_block() {
                        parent_block.borrow_mut().push_block(Block::new_leaf(
                            LeafBlockTypes::Code,
                            ByteSpan::new(0, 0),
                            String::new(),
                        ));
                        determine_entrance_exit_of_code_block(
                            &mut in_code_block,
                            valid_first_token.kind,
                            delta,
                        );
                    }
                }
                TokenKind::Text => {
                    if !self.check_for_ordered_list(
                        reference_string_chars,
                        line_count,
                        valid_first_token,
                    ) {
                        parent_block.borrow_mut().push_block(Block::new_leaf(
                            LeafBlockTypes::Paragraph,
                            ByteSpan::new(0, 0),
                            String::new(),
                        ));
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
                            self.push_contianer_block(
                                parent_block,
                                Block::Container(ContainerBlock {
                                    kind: ContainerBlocksTypes::ListUnordered,
                                    byte_span: ByteSpan { start: 0, end: 0 },
                                    leaf_blocks: vec![],
                                }),
                            );
                        }
                    } else {
                        self.push_thematic_break_if_valid(
                            parent_block,
                            &currently_open_block,
                            token,
                        );
                    }
                }
                TokenKind::Underscore => {
                    self.push_thematic_break_if_valid(parent_block, &currently_open_block, token);
                }
                TokenKind::Pipe => {
                    //TODO: Tables
                }
                TokenKind::WhiteSpace | TokenKind::Indent => {
                    if (delta >= 4 && valid_first_token.kind == TokenKind::WhiteSpace)
                        || valid_first_token.kind == TokenKind::Indent
                    {
                        parent_block.borrow_mut().push_block(Block::new_leaf(
                            LeafBlockTypes::IndentedCode,
                            ByteSpan::new(0, 0),
                            String::new(),
                        ));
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
        }
    }

    fn push_multiline_block(
        &self,
        parent_block: RefCell<Block>,
        currently_open_block: &Option<Block>,
    ) {
        if let Some(open_block) = currently_open_block {
            match open_block {
                Block::Container(container) => {
                    self.push_contianer_block(parent_block, Block::Container(*container));
                }
                Block::Leaf(leaf) => {
                    self.push_leaf_block(parent_block, Block::Leaf(*leaf));
                }
            }
        }
    }

    fn check_for_ordered_list(
        &self,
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
            todo!("self.extend_or_close_block(line_count, ContainerBlocksTypes::ListOrdered);");
            true
        } else {
            false
        }
    }
    fn push_thematic_break_if_valid(
        &self,
        parent_block: RefCell<Block>,
        open_block: &Option<Block>,
        token: &[Token],
    ) {
        let valid_thematic_break = self.is_thematic_break(token);
        if valid_thematic_break {
            // self.push_contianer_block(block);
            // open_blocks.clear();
        }
        self.push_leaf_block(
            parent_block,
            Block::new_leaf(
                LeafBlockTypes::ThematicBreak,
                ByteSpan::new(0, 0),
                String::new(),
            ),
        );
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
    fn is_indented_code_block(&mut self, token: &[Token]) -> bool {
        let first = token.first();
        //A thematic_break may start with up to 3 Spaces
        if let Some(first_token) = first {
            if first_token.kind == TokenKind::WhiteSpace
                && (first_token.end - first_token.start + 1) >= 4
            {
                return true;
            }
            if first_token.kind == TokenKind::Indent {
                return true;
            }
        }
        false
    }

    fn determine_heading(&self, parent_block: RefCell<Block>, token: &[Token], delta: usize) {
        // ATX Heading are 1 to 6 # followed by Spaces, Indents or NewLine
        if delta <= 6
            && (token.get(1).is_some_and(|second_token| {
                second_token.kind == TokenKind::WhiteSpace || second_token.kind == TokenKind::Indent
            }) || token.get(1).is_none())
        {
            self.push_leaf_block(
                parent_block,
                Block::new_leaf(
                    LeafBlockTypes::Heading(
                        HeadingDepth::from_usize(delta).expect("Validated heading before this"),
                    ),
                    ByteSpan::new(0, 0),
                    String::new(),
                ),
            )
        }
    }
    fn push_leaf_block(&self, parrent_block: RefCell<Block>, block: Block) {
        let to_edit_block: &mut Block = &mut parrent_block.borrow_mut();
        let push_succesfull = to_edit_block.push_block(block);
        if push_succesfull.is_err() {
            panic!("Found Block which should not have Child but does")
        }
    }
    fn push_contianer_block(&self, current_open_block: RefCell<Block>, block: Block) {
        let push_succesfull = current_open_block.borrow_mut().push_block(block);
        todo!();
        //
        //self.parse_block(nodes, reference_string_chars);
        if push_succesfull.is_err() {
            panic!("Found Block which should not have Child but does")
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
