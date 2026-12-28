//! Turns plain ADL code into tokens.

/// Every token that an ADL file can have
#[derive(Debug, PartialEq)]
pub enum Tokens {
    /// Words without quotes, like `hi` or `box`
    Name(String),
    /// A `:`
    Colon,
    /// A `[`
    RightBracket,
    /// A `]`
    LeftBracket,
}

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

            'a'..='z' => {
                let mut word: Vec<char> = Vec::new();

                word.push(char);
                while let Some(letter) = chars.peek() {
                    if matches!(letter, 'a'..='z' | '_') {
                        word.push(chars.next().unwrap());
                    } else {
                        break;
                    };
                }

                tokens.push(Tokens::Name(word.into_iter().collect()));
            }

            _ => todo!("unknown character"),
        }
    }

    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_line_becomes_tokens() {
        assert_eq!(
            tokenize("hi: box []"),
            vec![
                Tokens::Name("hi".to_string()),
                Tokens::Colon,
                Tokens::Name("box".to_string()),
                Tokens::LeftBracket,
                Tokens::RightBracket
            ]
        )
    }
}
