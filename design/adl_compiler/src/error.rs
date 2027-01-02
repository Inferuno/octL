//! The error handler of ADL

use crate::{
    parser::{self, BOX_KINDS},
    tokenizer::{self, TokenKind},
};

fn find_line(text: &str, start: usize) -> usize {
    text[..start].matches("\n").count() + 1
}

fn find_column(text: &str, start: usize) -> usize {
    text[..start]
        .rsplit('\n')
        .next()
        .unwrap_or("")
        .chars()
        .count()
}

/// The errors that a file can have
#[derive(Debug, PartialEq)]
pub enum FileError {
    /// A tokenizer error
    Tokenizer(tokenizer::Error),
    /// A parser error
    Parser(parser::Problem),
}

/// Where and what an error message is
pub struct ErrorMessage {
    /// The error message
    pub message: String,
    /// The error's line
    pub line: usize,
    /// The error's column
    pub column: usize,
    /// The token/words length
    pub length: usize,
    /// A tip to guide you to fixing your error
    ///
    /// In a tip, you can use `<(<` and `>)>` which means: "italicize this part"
    pub tip: Option<String>,
}

/// Gets the text and error type and handles it into a formatted error
pub fn handle_error(error: FileError, text: &str) -> ErrorMessage {
    match error {
        FileError::Parser(problem) => {
            let start = problem.start;
            let line = find_line(text, start);
            let column = find_column(text, start);

            let mut tip = None;

            let (message, length) = match problem.error {
                parser::ErrorKind::ExpectedName(found) => (
                    format!(
                        "expected a name, but found: {}",
                        prettify(found.as_ref().unwrap_or(&TokenKind::EndOfFile))
                    ),
                    find_length(found.as_ref().unwrap_or(&TokenKind::EndOfFile)),
                ),

                parser::ErrorKind::ExpectedValue(found) => (
                    format!(
                        "expected a value, but found: {}",
                        prettify(found.as_ref().unwrap_or(&TokenKind::EndOfFile))
                    ),
                    find_length(found.as_ref().unwrap_or(&TokenKind::EndOfFile)),
                ),

                parser::ErrorKind::UnexpectedToken { expected, found } => (
                    format!(
                        "expected {}, but found: {}",
                        prettify(&expected),
                        prettify(found.as_ref().unwrap_or(&TokenKind::EndOfFile))
                    ),
                    find_length(found.as_ref().unwrap_or(&TokenKind::EndOfFile)),
                ),

                parser::ErrorKind::UnknownBoxKind(found) => {
                    tip = get_typo_tip(&found);
                    (
                        format!("expected a box kind, but found: `{found}`"),
                        found.len(),
                    )
                }

                parser::ErrorKind::UnknownHeaderWord(found) => {
                    (format!("`{found}` can't go in a header"), found.len())
                }
            };

            ErrorMessage {
                message,
                line,
                column,
                length,
                tip,
            }
        }
        FileError::Tokenizer(error) => {
            let start = error.start;
            let line = find_line(text, start);
            let column = find_column(text, start);

            let message = match error.kind {
                tokenizer::ErrorKind::UnclosedString => "expected a closing `\"`".to_string(),
                tokenizer::ErrorKind::UnknownCharacter(ch) => format!("unknown character: `{ch}`"),
            };

            ErrorMessage {
                message,
                line,
                column,
                length: 1,
                tip: None,
            }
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

fn find_length(token: &TokenKind) -> usize {
    match token {
        TokenKind::EndOfFile => 1,
        TokenKind::Colon => 1,
        TokenKind::Color(found) => found.len() + 1,
        TokenKind::Comma => 1,
        TokenKind::DocComment(com) => 3 + com.len(),
        TokenKind::Dollar => 1,
        TokenKind::Dot => 1,
        TokenKind::LeftBrace => 1,
        TokenKind::LeftBracket => 1,
        TokenKind::LeftParen => 1,
        TokenKind::Name(string) => string.len(),
        TokenKind::Number(num) => num.to_string().len(),
        TokenKind::Percent => 1,
        TokenKind::RightBrace => 1,
        TokenKind::RightBracket => 1,
        TokenKind::RightParen => 1,
        TokenKind::Slash => 1,
        TokenKind::Text(text) => 2 + text.len(),
    }
}

// trust me, you understand this function as much as me... (I don't get it at all)
fn score(typed: &str, known: &str) -> usize {
    if typed.len() == 0 {
        return known.len();
    }
    if known.len() == 0 {
        return typed.len();
    }

    let mut typed_chs = typed.chars();
    let mut known_chs = known.chars();

    let (tch, kch) = (typed_chs.next().unwrap(), known_chs.next().unwrap());

    if tch == kch {
        return score(typed_chs.as_str(), known_chs.as_str());
    }

    let changed = score(typed_chs.as_str(), known_chs.as_str());
    let took_out = score(typed_chs.as_str(), known);
    let added = score(typed, known_chs.as_str());

    changed.min(took_out).min(added) + 1
}

fn get_typo_tip(typed: &str) -> Option<String> {
    let mut scores = Vec::new();

    for kind in BOX_KINDS {
        let limit = kind.len().div_ceil(3);

        let score = score(typed, kind);

        if score <= limit {
            scores.push((*kind, score));
        }
    }

    scores.sort_by_key(|(_, value)| *value);
    let Some((guessed, _)) = scores.first() else {
        return None;
    };

    // <(< + >)> mean insert italic color codes
    Some(format!("did you mean `<(<{guessed}>)>`?"))
}

/// Finds the start of an error
pub fn find_start(error: &FileError) -> usize {
    match error {
        FileError::Parser(problem) => problem.start,
        FileError::Tokenizer(error) => error.start,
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

    #[test]
    fn find_column_finds_the_correct_column() {
        assert_eq!(find_column("hi:", 3), 3);
        assert_eq!(find_column("hi: box [\n   ", 13), 3);
        assert_eq!(find_column("hi: box [\n   text: 5,\n", 22), 0);
    }

    #[test]
    // my genius of naming (also thanks for looking at this, means a lot to me)
    fn scores_score_correctly() {
        assert_eq!(score("row", "row"), 0);
        assert_eq!(score("bx", "box"), 1);
        assert_eq!(score("roww", "row"), 1);
        assert_eq!(score("colmn", "column"), 1);
        assert_eq!(score("colunm", "column"), 2);
        assert_eq!(score("super", "layers"), 4);
    }
}
