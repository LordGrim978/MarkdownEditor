use core::range::RangeInclusive;

use crate::Lexer::Token;

enum Nodes {
    Root,
    Blockquote,
    Break,
    Code,
    Definition,
    Emphasis,
    Heading,
    Html,
    Image,
    ImageReference,
    InlineCode,
    Link,
    LinkReference,
    List,
    ListItem,
    Paragraph,
    Strong,
    Text,
    ThematicBreak,
}

struct Ast {
    node: Nodes,
    children: Vec<Ast>,
}

enum ReferenceType {}

struct Parser {
    tokens: Vec<Token>,
}
