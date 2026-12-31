//! The error handler of ADL

use crate::{
    parser,
    tokenizer::{self, TokenKind},
};

fn find_line(text: &str, start: usize) -> usize {
    text[..start].matches("\n").count() + 1
}

/// The errors that a file can have
#[derive(Debug, PartialEq)]
pub enum FileError {
    /// A tokenizer error
    Tokenizer(tokenizer::Error),
    /// A parser error
    Parser(parser::Problem),
}

/// Gets the text and error type and handles it into a formatted error
pub fn handle_error(error: FileError, text: &str) -> (String, usize) {
    match error {
        FileError::Parser(problem) => {
            let start = problem.start;
            let line = find_line(text, start);

            let message = match problem.error {
                parser::ErrorKind::ExpectedName(found) => {
                    format!(
                        "expected a name, but found: {}",
                        prettify(found.as_ref().unwrap_or(&TokenKind::EndOfFile))
                    )
                }

                parser::ErrorKind::ExpectedValue(found) => {
                    format!(
                        "expected a value, but found: {}",
                        prettify(found.as_ref().unwrap_or(&TokenKind::EndOfFile))
                    )
                }

                parser::ErrorKind::UnexpectedToken { expected, found } => {
                    format!(
                        "expected {}, but found: {}",
                        prettify(&expected),
                        prettify(found.as_ref().unwrap_or(&TokenKind::EndOfFile))
                    )
                }

                parser::ErrorKind::UnknownBoxKind(found) => {
                    format!("expected a box kind, but found: `{found}`")
                }

                parser::ErrorKind::UnknownHeaderWord(found) => {
                    format!("`{found}` can't go in a header")
                }
            };

            (message, line)
        }
        FileError::Tokenizer(error) => {
            let start = error.start;
            let line = find_line(text, start);

            let message = match error.kind {
                tokenizer::ErrorKind::UnclosedString => "expected a closing `\"`".to_string(),
                tokenizer::ErrorKind::UnknownCharacter(ch) => format!("unknown character: `{ch}`"),
            };

            (message, line)
        }
    }
}

fn prettify(token: &TokenKind) -> String {
    match token {
        TokenKind::EndOfFile => "the end of the file".to_string(),
        TokenKind::Colon => "a `:`".to_string(),
        TokenKind::Color(found) => format!("the color {found}"),
        TokenKind::Comma => "a `,`".to_string(),
        TokenKind::DocComment(_) => "a doc comment".to_string(),
        TokenKind::Dollar => "a `$`".to_string(),
        TokenKind::Dot => "a `.`".to_string(),
        TokenKind::LeftBrace => "a `{`".to_string(),
        TokenKind::LeftBracket => "a `[`".to_string(),
        TokenKind::LeftParen => "a `(`".to_string(),
        TokenKind::Name(string) => format!("the name `{string}`"),
        TokenKind::Number(num) => format!("the number `{num}`"),
        TokenKind::Percent => "a `%`".to_string(),
        TokenKind::RightBrace => "a `}`".to_string(),
        TokenKind::RightBracket => "a `]`".to_string(),
        TokenKind::RightParen => "a `)`".to_string(),
        TokenKind::Slash => "a `/`".to_string(),
        TokenKind::Text(_) => "some text".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_line_finds_the_correct_line() {
        assert_eq!(find_line("hi:", 3), 1);
        assert_eq!(find_line("hi: box [\n   ", 13), 2);
        assert_eq!(find_line("hi: box [\n   text: 5,\n", 22), 3);
    }
}
