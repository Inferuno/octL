//! Turns plain ADL code into tokens.

/// The file type
#[derive(Debug, PartialEq)]
pub enum FileType {
    /// the ADL file type
    Design,
    /// the ADLS file type
    Style,
}

/// Every token that an ADL file can have
#[derive(Debug, PartialEq)]
pub enum TokenKind {
    /// The first line of a file, like `ADL 1.0`
    Version {
        /// The file type, either ADL or ADLS
        file_type: FileType,
        /// The version number, like `1.0`
        number: String,
    },

    // Multi char tokens
    /// Words without quotes, like `hi` or `box`
    Name(String),
    /// A string, like `"string!"`
    Text(String),
    /// A documentation comment, like `/// this is a doc`
    DocComment(String),
    /// A number, like `4.2`
    Number(f32),
    /// A color, like `#ffffff`
    Color(String),

    // Single char tokens
    /// A `:`
    Colon,
    /// A `,`
    Comma,
    /// A `.`
    Dot,
    /// A `/`
    Slash,
    /// A `$`
    Dollar,
    /// A `%`
    Percent,

    /// A `[`
    LeftBracket,
    /// A `]`
    RightBracket,
    /// A `(`
    LeftParen,
    /// A `)`
    RightParen,
    /// A `{`
    LeftBrace,
    /// A `}`
    RightBrace,
}

/// Every error the tokenizer can come across
#[derive(Debug, PartialEq)]
pub enum ErrorKind {
    /// An unknown character, like `@`
    UnknownCharacter(char),
    /// An unclosed string, like `"un`
    UnclosedString,
    /// When there isn't a version at the top
    MissingVersion,
}

/// A single token
#[derive(Debug, PartialEq)]
pub struct Token {
    /// The token's kind
    pub kind: TokenKind,
    /// Where the token starts in the file (in bytes)
    pub start: usize,
}

/// A single error
#[derive(Debug, PartialEq)]
pub struct Error {
    /// The error's kind
    kind: ErrorKind,
    /// Where the error starts in the file (in bytes)
    start: usize,
}

/// The tokens and errors that tokenize produces
#[derive(Debug, PartialEq)]
pub struct Tokenized {
    /// The tokens that tokenize produces
    pub tokens: Vec<Token>,
    /// The errors that tokenize produces
    pub errors: Vec<Error>,
}

/// Turns plain ADL code into tokens
pub fn tokenize(input: &str) -> Tokenized {
    let mut chars = input.char_indices().peekable();

    let mut tokens: Vec<Token> = Vec::new();
    let mut problems: Vec<Error> = Vec::new();

    let mut version_words = input.lines().next().unwrap_or("").split_whitespace();
    match (version_words.next(), version_words.next()) {
        (Some("ADL"), Some(version)) => tokens.push(Token {
            kind: TokenKind::Version {
                file_type: FileType::Design,
                number: version.to_string(),
            },
            start: 0,
        }),
        (Some("ADLS"), Some(version)) => tokens.push(Token {
            kind: TokenKind::Version {
                file_type: FileType::Style,
                number: version.to_string(),
            },
            start: 0,
        }),

        _ => problems.push(Error {
            kind: ErrorKind::MissingVersion,
            start: 0,
        }),
    }

    if !tokens.is_empty() {
        while let Some(_) = chars.next_if(|(_, letter)| *letter != '\n') {}
    }

    while let Some((index, char)) = chars.next() {
        if char::is_whitespace(char) {
            continue;
        }

        let token_kind = match char {
            // Single character tokens
            ':' => TokenKind::Colon,
            ',' => TokenKind::Comma,
            '.' => TokenKind::Dot,
            '$' => TokenKind::Dollar,
            '%' => TokenKind::Percent,

            '[' => TokenKind::LeftBracket,
            ']' => TokenKind::RightBracket,
            '(' => TokenKind::LeftParen,
            ')' => TokenKind::RightParen,
            '{' => TokenKind::LeftBrace,
            '}' => TokenKind::RightBrace,

            // Names
            'a'..='z' => {
                let mut words = String::new();

                words.push(char);
                while let Some((_, letter)) =
                    chars.next_if(|(_, letter)| matches!(letter, 'a'..='z' | '_' | '0'..='9'))
                {
                    words.push(letter);
                }

                TokenKind::Name(words)
            }

            // Strings
            '"' => {
                let mut words = String::new();

                while let Some((_, letter)) = chars.next_if(|(_, letter)| *letter != '"') {
                    words.push(letter);
                }
                chars.next();
                if chars.next().is_none() {
                    problems.push(Error {
                        kind: ErrorKind::UnclosedString,
                        start: index,
                    });
                }

                TokenKind::Text(words)
            }

            // Comments
            '/' => {
                let mut words = String::new();

                if chars.next_if(|(_, char)| *char == '/').is_some() {
                    if chars.next_if(|(_, char)| *char == '/').is_some() {
                        while let Some((_, letter)) = chars.next_if(|(_, letter)| *letter != '\n') {
                            words.push(letter);
                        }
                        TokenKind::DocComment(words.trim().to_string())
                    } else {
                        while let Some(_) = chars.next_if(|(_, letter)| *letter != '\n') {}
                        continue;
                    }
                } else {
                    TokenKind::Slash
                }
            }

            // Number
            '0'..='9' => {
                let mut numbers = String::new();

                numbers.push(char);
                while let Some((_, number)) = chars.next_if(|(_, number)| number.is_ascii_digit()) {
                    numbers.push(number);
                }

                // check for '.'
                if chars.next_if(|(_, char)| *char == '.').is_some() {
                    numbers.push('.');
                }

                while let Some((_, number)) = chars.next_if(|(_, number)| number.is_ascii_digit()) {
                    numbers.push(number);
                }

                TokenKind::Number(numbers.parse().unwrap())
            }

            // Colors
            '#' => {
                let mut color = String::new();

                while let Some((_, char)) = chars.next_if(|(_, char)| char.is_ascii_hexdigit()) {
                    color.push(char);
                }

                TokenKind::Color(color)
            }

            other => {
                problems.push(Error {
                    kind: ErrorKind::UnknownCharacter(other),
                    start: index,
                });
                continue;
            }
        };

        tokens.push(Token {
            kind: token_kind,
            start: index,
        });
    }

    Tokenized {
        tokens: tokens,
        errors: problems,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use TokenKind::*;

    fn kinds(input: &str) -> Vec<TokenKind> {
        tokenize(input)
            .tokens
            .into_iter()
            .map(|token| token.kind)
            .collect()
    }

    #[test]
    fn basic_line_becomes_tokens() {
        assert_eq!(
            kinds("hi: box []"),
            vec![
                Name("hi".to_string()),
                Colon,
                Name("box".to_string()),
                LeftBracket,
                RightBracket
            ]
        )
    }

    #[test]
    fn strings_get_tokenized() {
        assert_eq!(
            kinds("text: \"Hello there\""),
            vec![
                Name("text".to_string()),
                Colon,
                Text("Hello there".to_string())
            ]
        )
    }

    #[test]
    fn doc_comments_are_stored_comments_are_not() {
        assert_eq!(
            kinds("/// aaa\n// gone"),
            vec![DocComment("aaa".to_string())]
        )
    }

    #[test]
    fn slash_is_separate_from_comments() {
        assert_eq!(kinds("/cute"), vec![Slash, Name("cute".to_string())])
    }

    #[test]
    fn symbols_get_tokenized() {
        assert_eq!(
            kinds("style(.colors.danger_1) {message} $cream %"),
            vec![
                Name("style".to_string()),
                LeftParen,
                Dot,
                Name("colors".to_string()),
                Dot,
                Name("danger_1".to_string()),
                RightParen,
                LeftBrace,
                Name("message".to_string()),
                RightBrace,
                Dollar,
                Name("cream".to_string()),
                Percent,
            ]
        );
    }

    #[test]
    fn whitespace_does_not_matter() {
        assert_eq!(
            kinds("hi: box [ text: \"hi\", ]"),
            kinds("hi: box [\n    text: \"hi\",\n]\n")
        );
    }

    #[test]
    fn text_keeps_slashes() {
        assert_eq!(
            kinds("\"https://google.com\""),
            vec![Text("https://google.com".to_string())]
        );
    }

    #[test]
    fn an_empty_file_has_no_tokens() {
        assert_eq!(kinds(""), vec![]);
    }

    #[test]
    fn a_number_is_a_number_token() {
        assert_eq!(kinds("3"), vec![Number(3.0)]);
    }

    #[test]
    fn a_decimal_is_a_number_token() {
        assert_eq!(kinds("3.4"), vec![Number(3.4)]);
    }

    #[test]
    fn multiple_dots_are_seperated() {
        assert_eq!(kinds("3.4.2"), vec![Number(3.4), Dot, Number(2.0)]);
    }

    #[test]
    fn a_hex_turns_to_a_color() {
        assert_eq!(kinds("#ffffff"), vec![Color("ffffff".to_string())]);
    }

    #[test]
    fn errors_are_found_and_nothing_stops() {
        assert_eq!(
            tokenize("ADL 1.0\nhi: @ box ^ [ text: \"oops").errors.len(),
            3
        );
    }

    #[test]
    fn something_without_an_error_is_fine() {
        assert_eq!(tokenize("ADL 1.0\nhi: box []").errors, vec![]);
    }
}
