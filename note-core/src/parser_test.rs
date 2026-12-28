#[cfg(test)]
mod tests {
    use crate::{Block, Parser};

    fn parser_string(string: &str) -> Block {
        let lexer = crate::Lexer::Lexer::new_from_str(string.to_string());

        let mut parser = Parser::Parser::default();
        let lexer_ouput = lexer.lex_file();

        parser.parse(&lexer_ouput, &string.chars().collect::<Vec<_>>()[..]);

        parser.ast
    }

    #[test]
    fn thematic_breaks() {
        let examples = [
            "***\n---\n___",
            "+++",
            "===",
            "--\n**\n__",
            " ***\n  ***\n   ***",
            "    ***",
            "Foo\n    ***",
            "_________________________________________",
            " - - -",
            " **  * ** * ** * **",
            "-     -      -      -",
            "- - - -    ",
            "_ _ _ _ a",
            "a-------",
            "----a--",
            "*-*",
            "- foo\n***\n- bar",
            "Foo\n***\nbar",
            "Foo\n---\nbar",
            "* Foo\n* * *\n* Bar",
            "- Foo\n- * * *",
        ];

        for example in examples {
            let ast = parser_string(example);
        }
        assert_eq!(2, 1)
    }

    #[test]
    fn fenced_code_blocks() {
        let examples = ["```\n<\n >\n```"];
    }

    #[test]
    fn fenced_paragraph() {
        let examples = [
            "aaa\n\nbbb",
            "aaa\nbbb\n\nccc\nddd",
            "aaa\n\n\n\nbbb",
            "   aaa\n bbb",
            "aaa\n                            bbb\n                                                             ccc",
            "   aaa\nbbb",
            "    aaa\nbbb",
            "aaa       \nbbb           ",
        ];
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
