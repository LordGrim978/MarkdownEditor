use std::fs;

use iced::{
    Alignment, Element, Theme,
    widget::{button, column, text},
};
use tracing::info;

#[derive(Debug)]
struct AppState {
    ast: note_core::BlockAst,
}

impl Default for AppState {
    fn default() -> Self {
        let chars = fs::read_to_string("markdown_test.md").unwrap();
        let lexer = note_core::OtherLexer::new("markdown_test.md").expect("Valid file");
        let lexed = lexer.lex_file();
        info!("{:?}", lexed);
        let mut parser = note_core::OtherParser::new();
        parser.parse_block(&lexed, &chars.chars().collect::<Vec<char>>()[..]);
        info!("{:?}", parser.ast);
        Self { ast: parser.ast }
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
    convert_ast_to_visual(&state.ast, 0)
}

fn convert_ast_to_visual(ast: &note_core::BlockAst, depth: usize) -> Element<'static, Message> {
    let node = format!("At Depth {depth}: {}", ast.node);
    let mut column = column![text(node).size(24)].align_x(Alignment::Center);
    let mut children = vec![];
    for child in &ast.children {
        children.push(convert_ast_to_visual(&child.borrow(), depth + 1));
    }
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
