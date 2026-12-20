use iced::{
    Element, Theme,
    widget::{button, column, text},
};
use tracing::info;

#[derive(Debug, Default)]
struct AppState {}

#[derive(Debug, Clone, Copy)]
enum Message {
    Exit,
}

fn update(_state: &mut AppState, _message: Message) {
    panic!("")
}

fn view(_state: &AppState) -> Element<Message> {
    column![
        text("Hello There").size(24),
        button(text("Exit")).on_press(Message::Exit)
    ]
    .into()
}

fn main() -> iced::Result {
    tracing_subscriber::fmt::init();
    let text = "```This is Some cool text```";
    let lexer = note_core::OtherLexer::new_from_str(text.to_string());
    let lexed = lexer.lex_file();
    let mut parser = note_core::OtherParser::new();
    parser.parse_block(&lexed, &text.chars().collect::<Vec<char>>()[..]);
    info!("{:?}", parser.ast);

    iced::application(AppState::default, update, view)
        .title("LordGrim")
        .theme(|_: &AppState| -> Theme { Theme::KanagawaDragon })
        .run()
}
