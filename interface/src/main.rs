use std::fs;

use iced::{
    Alignment, Element, Theme,
    widget::{button, column, text},
};
use tracing::info;

#[derive(Debug)]
struct AppState {
    ast: note_core::Block,
    reference_chars: Vec<String>,
}

impl Default for AppState {
    fn default() -> Self {
        let to_parse_file = "markdown_simple.md";
        let chars = fs::read_to_string(to_parse_file).unwrap();
        let lexer = note_core::OtherLexer::new(to_parse_file).expect("Valid file");
        let lexed = lexer.lex_file();
        let mut parser = note_core::OtherParser::default();
        parser.parse(&lexed, &chars.chars().collect::<Vec<char>>()[..]);
        let lines: Vec<String> = chars
            .lines()
            .map(|str_slice| str_slice.to_string())
            .collect();
        info!("{:?}", parser.ast);
        info!("{:?}", lines);
        Self {
            ast: parser.ast,
            reference_chars: lines,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Message {
    Exit,
}

fn update(_state: &mut AppState, _message: Message) {
    panic!("")
}

fn view(state: &AppState) -> Element<Message> {
    convert_ast_to_visual(&state.ast, 0, &state.reference_chars)
}

fn convert_ast_to_visual(
    ast: &note_core::Block,
    depth: usize,
    lines: &Vec<String>,
) -> Element<'static, Message> {
    let mut children = vec![];
    let text_str = match ast {
        note_core::Block::Leaf(block) => {
            let node = format!(
                "LeafBlock at Depth {depth}: {:?}, spanning: {:?}",
                block.kind, block.byte_span
            );
            node
        }
        note_core::Block::Container(block) => {
            let node = format!("ContainerBlock at Depth {depth}: {:?}", block.kind,);
            for child in &block.children {
                children.push(convert_ast_to_visual(child, depth + 1, lines));
            }
            node
        }
    };
    let mut column = column![text(text_str).size(24)].align_x(Alignment::Center);
    for element in children {
        column = column.push(element);
    }
    column.into()
}

fn main() -> iced::Result {
    tracing_subscriber::fmt::init();

    iced::application(AppState::default, update, view)
        .title("LordGrim")
        .theme(|_: &AppState| -> Theme { Theme::KanagawaDragon })
        .run()
}
