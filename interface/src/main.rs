use std::fs;

use iced::{
    Alignment, Element, Theme,
    widget::{button, column, text},
};
use note_core::BlockTypes;
use tracing::info;

#[derive(Debug)]
struct AppState {
    ast: note_core::BlockAst,
    reference_chars: Vec<String>,
}

impl Default for AppState {
    fn default() -> Self {
        let chars = fs::read_to_string("markdown_test.md").unwrap();
        let lexer = note_core::OtherLexer::new("markdown_test.md").expect("Valid file");
        let lexed = lexer.lex_file();
        let mut parser = note_core::OtherParser::new();
        parser.parse_block(&lexed, &chars.chars().collect::<Vec<char>>()[..]);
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
    ast: &note_core::BlockAst,
    depth: usize,
    lines: &Vec<String>,
) -> Element<'static, Message> {
    let start = ast.node.line_start;
    let mut end = if ast.node.kind != BlockTypes::Root {
        ast.node.line_end
    } else {
        0
    };
    if end >= lines.len() - 1 {
        end = lines.len() - 1;
    }

    let node = format!(
        "{depth}: {:?}, with text: {:?}",
        ast.node.kind,
        lines[start..=end]
            .iter()
            .fold(String::new(), |acc, delta| format!("{acc}\n{delta}"))
    );
    let mut column = column![text(node).size(24)].align_x(Alignment::Center);
    let mut children = vec![];
    for child in &ast.children {
        children.push(convert_ast_to_visual(&child.borrow(), depth + 1, lines));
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
