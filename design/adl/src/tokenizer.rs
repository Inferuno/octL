//! Turns plain ADL code into tokens.

/// Every token that an ADL file can have
#[derive(Debug, PartialEq)]
pub enum Tokens {
    /// Words without quotes, like `hi` or `box`
    Name(String),
    /// A string, like `"string!"`
    Text(String),
    /// A documentational comment, like `/// this is a doc`
    DocComment(String),

    // Single char tokens
    /// A `:`
    Colon,
    /// A `[`
    RightBracket,
    /// A `]`
    LeftBracket,
    /// A `,`
    Comma,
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
            '[' => tokens.push(Tokens::LeftBracket),
            ']' => tokens.push(Tokens::RightBracket),
            ',' => tokens.push(Tokens::Comma),

            // Names
            'a'..='z' => {
                let mut words: String = String::new();

                words.push(char);
                while let Some(letter) = chars.next_if(|letter| matches!(letter, 'a'..='z' | '_')) {
                    words.push(letter);
                }

                tokens.push(Tokens::Name(words));
            }

            // Strings
            '"' => {
                let mut words: String = String::new();

                while let Some(letter) = chars.next_if(|letter| *letter != '"') {
                    words.push(letter);
                }
                chars.next();

                tokens.push(Tokens::Text(words));
            }

            // Comments
            '/' => {
                let mut words: String = String::new();

                if chars.next_if_eq(&'/').is_some() {
                    if chars.next_if_eq(&'/').is_some() {
                        while let Some(letter) = chars.next_if(|letter| *letter != '\n') {
                            words.push(letter);
                        }
                        tokens.push(Tokens::DocComment(words.trim().to_string()));
                    } else {
                        while let Some(_) = chars.next_if(|letter| *letter != '\n') {}
                    }
                }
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
}
