use std::time;

use tracing::info;

mod Lexer;
mod Parser;

fn main() {
    let now = time::Instant::now();
    let text = lipsum::lipsum(3_000_000);
    // println!("{text}");
    let lexer = Lexer::Lexer::new_from_str(text);
    let output = lexer.lex_file();
    println!("{:?}", now.elapsed());
    // println!("{:?}", output);
}
