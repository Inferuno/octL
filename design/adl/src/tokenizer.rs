//! Turns plain ADL code into tokens.

/// Every token that an ADL file can have
#[derive(Debug, PartialEq)]
pub enum Tokens {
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

/// Turns plain ADL code into tokens
pub fn tokenize(input: &str) -> Vec<Tokens> {
    let mut chars = input.chars().peekable();

    let mut tokens: Vec<Tokens> = Vec::new();

    while let Some(char) = chars.next() {
        if char::is_whitespace(char) {
            continue;
        }

        match char {
            // Single character tokens
            ':' => tokens.push(Tokens::Colon),
            ',' => tokens.push(Tokens::Comma),
            '.' => tokens.push(Tokens::Dot),
            '$' => tokens.push(Tokens::Dollar),
            '%' => tokens.push(Tokens::Percent),

            '[' => tokens.push(Tokens::LeftBracket),
            ']' => tokens.push(Tokens::RightBracket),
            '(' => tokens.push(Tokens::LeftParen),
            ')' => tokens.push(Tokens::RightParen),
            '{' => tokens.push(Tokens::LeftBrace),
            '}' => tokens.push(Tokens::RightBrace),

            // Names
            'a'..='z' => {
                let mut words = String::new();

                words.push(char);
                while let Some(letter) =
                    chars.next_if(|letter| matches!(letter, 'a'..='z' | '_' | '0'..='9'))
                {
                    words.push(letter);
                }

                tokens.push(Tokens::Name(words));
            }

            // Strings
            '"' => {
                let mut words = String::new();

                while let Some(letter) = chars.next_if(|letter| *letter != '"') {
                    words.push(letter);
                }
                chars.next();

                tokens.push(Tokens::Text(words));
            }

            // Comments
            '/' => {
                let mut words = String::new();

                if chars.next_if_eq(&'/').is_some() {
                    if chars.next_if_eq(&'/').is_some() {
                        while let Some(letter) = chars.next_if(|letter| *letter != '\n') {
                            words.push(letter);
                        }
                        tokens.push(Tokens::DocComment(words.trim().to_string()));
                    } else {
                        while let Some(_) = chars.next_if(|letter| *letter != '\n') {}
                    }
                } else {
                    tokens.push(Tokens::Slash);
                }
            }

            // Number
            '0'..='9' => {
                let mut numbers = String::new();

                numbers.push(char);
                while let Some(number) = chars.next_if(|number| number.is_ascii_digit()) {
                    numbers.push(number);
                }

                // check for '.'
                if chars.next_if_eq(&'.').is_some() {
                    numbers.push('.');
                }

                while let Some(number) = chars.next_if(|number| number.is_ascii_digit()) {
                    numbers.push(number);
                }

                tokens.push(Tokens::Number(numbers.parse().unwrap()));
            }

            // Colors
            '#' => {
                let mut color = String::new();

                while let Some(char) = chars.next_if(|char| char.is_ascii_hexdigit()) {
                    color.push(char);
                }

                tokens.push(Tokens::Color(color));
            }

            _ => todo!("unknown character"),
        }
    }

    tokens
}

#[cfg(test)]
mod tests {
    use super::*;
    use Tokens::*;

    #[test]
    fn basic_line_becomes_tokens() {
        assert_eq!(
            tokenize("hi: box []"),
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
            tokenize("text: \"Hello there\""),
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
            tokenize("/// aaa\n// gone"),
            vec![DocComment("aaa".to_string())]
        )
    }

    #[test]
    fn slash_is_separate_from_comments() {
        assert_eq!(tokenize("/cute"), vec![Slash, Name("cute".to_string())])
    }

    #[test]
    fn symbols_get_tokenized() {
        assert_eq!(
            tokenize("style(.colors.danger_1) {message} $cream %"),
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
            tokenize("hi: box [ text: \"hi\", ]"),
            tokenize("hi: box [\n    text: \"hi\",\n]\n")
        );
    }

    #[test]
    fn text_keeps_slashes() {
        assert_eq!(
            tokenize("\"https://google.com\""),
            vec![Text("https://google.com".to_string())]
        );
    }

    #[test]
    fn an_empty_file_has_no_tokens() {
        assert_eq!(tokenize(""), vec![]);
    }

    #[test]
    fn a_number_is_a_number_token() {
        assert_eq!(tokenize("3"), vec![Number(3.0)]);
    }

    #[test]
    fn a_decimal_is_a_number_token() {
        assert_eq!(tokenize("3.4"), vec![Number(3.4)]);
    }

    #[test]
    fn multiple_dots_are_seperated() {
        assert_eq!(tokenize("3.4.2"), vec![Number(3.4), Dot, Number(2.0)]);
    }

    #[test]
    fn a_hex_turns_to_a_color() {
        assert_eq!(tokenize("#ffffff"), vec![Color("ffffff".to_string())]);
    }
}
