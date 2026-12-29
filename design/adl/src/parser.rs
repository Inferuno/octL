//! Turns ADL code into an AST

use std::{iter::Peekable, vec::IntoIter};

use crate::tokenizer::{Token, TokenKind};

/// A single node on the AST
#[derive(Debug, PartialEq)]
pub struct BoxNode {
    /// The node's name
    pub name: String,
    /// The node's header
    pub header: Header,
    /// The node's settings
    pub settings: Vec<Setting>,
    /// A boxes children
    pub children: Vec<BoxNode>,
}

/// A node's header
#[derive(Debug, PartialEq)]
pub struct Header {
    /// What the kind of box it is
    pub kind: Kind,
    /// The share the box has
    pub share: Option<Value>,
}

/// A single setting
#[derive(Debug, PartialEq)]
pub struct Setting {
    /// The name of the setting
    pub name: String,
    /// The value of the setting
    pub value: Value,
}

/// The kind of boxes there are
#[derive(Debug, PartialEq)]
pub enum Kind {
    /// Holds words or a picture
    Box,
    /// A box you can press
    Button,
    /// A box you can type in
    Input,
    /// An empty box that the program can draw in
    Canvas,
    /// Boxes side by side
    Row,
    /// Boxes stacked on each other
    Column,
    /// Boxes in front of each other, with the last on top
    Layers,
    /// Make one box for each thing the program gives it
    List,
}

/// The values that a setting can hold
#[derive(Debug, PartialEq)]
pub enum Value {
    /// A word value, like `text: ""`
    Words(String),
    /// A number value, like `padding: 4`
    Number(f32),
    /// A color value, like `#ffffff`
    Color(String),
    /// A name, like `padding: small`
    Name(String),
}

struct Tokens {
    tokens: Peekable<IntoIter<Token>>,
}

impl Tokens {
    fn expect(&mut self, expected_kind: TokenKind) {
        match self.tokens.next() {
            Some(token) if token.kind == expected_kind => {}
            other => todo!("expected {expected_kind:?}, got {other:?}"),
        };
    }

    fn expect_name(&mut self) -> String {
        match self.tokens.next() {
            Some(Token {
                kind: TokenKind::Name(name),
                ..
            }) => name,
            other => todo!("expected a value, got {other:?}"),
        }
    }

    fn expect_settings(&mut self) -> Vec<Setting> {
        let mut settings = Vec::new();

        while matches!(
            self.tokens.peek(),
            Some(Token {
                kind: TokenKind::Name(_),
                ..
            })
        ) {
            settings.push(self.expect_setting());

            self.tokens.next_if(|token| token.kind == TokenKind::Comma);
        }

        settings
    }

    fn expect_setting(&mut self) -> Setting {
        let name = self.expect_name();

        self.expect(TokenKind::Colon);

        let value = self.expect_value();

        Setting { name, value }
    }

    fn expect_value(&mut self) -> Value {
        match self.tokens.next() {
            Some(Token {
                kind: TokenKind::Text(words),
                ..
            }) => Value::Words(words),
            Some(Token {
                kind: TokenKind::Color(color),
                ..
            }) => Value::Color(color),
            Some(Token {
                kind: TokenKind::Number(num),
                ..
            }) => Value::Number(num),
            Some(Token {
                kind: TokenKind::Name(name),
                ..
            }) => Value::Name(name),
            other => todo!("expected a value, got {other:?}"),
        }
    }

    fn expect_header(&mut self) -> Header {
        let word = self.expect_name();

        let kind = match word.as_str() {
            "box" => Kind::Box,
            "button" => Kind::Button,
            "input" => Kind::Input,
            "canvas" => Kind::Canvas,
            "row" => Kind::Row,
            "column" => Kind::Column,
            "layers" => Kind::Layers,
            "list" => Kind::List,
            _ => todo!("missing word"),
        };

        let mut share = None;

        while self
            .tokens
            .next_if(|token| token.kind == TokenKind::Comma)
            .is_some()
        {
            match self.expect_name().as_str() {
                "share" => {
                    self.expect(TokenKind::LeftParen);
                    share = Some(self.expect_value());
                    self.expect(TokenKind::RightParen);
                }
                _ => todo!("unknown header word"),
            }
        }

        Header { kind, share: share }
    }
}

/// Turns a list of tokens into a box node
pub fn parse(tokens: Vec<Token>) -> BoxNode {
    let mut tokens = Tokens {
        tokens: tokens.into_iter().peekable(),
    };

    let name = tokens.expect_name();

    tokens.expect(TokenKind::Colon);

    let header = tokens.expect_header();

    tokens.expect(TokenKind::LeftBracket);

    let settings = tokens.expect_settings();

    tokens.expect(TokenKind::RightBracket);

    BoxNode {
        name: name,
        header: header,
        settings: settings,
        children: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::tokenizer::tokenize;

    #[test]
    fn parse_parses_basic_tokens() {
        assert_eq!(
            parse(tokenize("hi: box []").tokens),
            BoxNode {
                name: "hi".to_string(),
                header: Header {
                    kind: Kind::Box,
                    share: None
                },
                settings: vec![],
                children: vec![]
            }
        )
    }

    #[test]
    fn all_4_value_types_get_saved() {
        let parsed = parse(
            tokenize(
                r#"hi: box [
            text: "hi",
            padding: 14,
            gap: small,
            text_color: #c92f2f
        ]"#,
            )
            .tokens,
        );

        assert_eq!(parsed.settings.len(), 4);
        assert_eq!(parsed.settings[1].value, Value::Number(14.0));
    }
}
