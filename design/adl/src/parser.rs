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
}

/// A node's header
#[derive(Debug, PartialEq)]
pub struct Header {
    /// What the kind of box it is
    pub kind: Kind,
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

/// Turns a list of tokens into a box node
pub fn parse(tokens: Vec<Token>) -> BoxNode {
    let mut tokens = tokens.into_iter().peekable();

    let name = expect_name(&mut tokens);

    expect(&mut tokens, TokenKind::Colon);

    let word = expect_name(&mut tokens);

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

    expect(&mut tokens, TokenKind::LeftBracket);
    expect(&mut tokens, TokenKind::RightBracket);

    BoxNode {
        name: name,
        header: Header { kind: kind },
    }
}

fn expect_name(tokens: &mut Peekable<IntoIter<Token>>) -> String {
    match tokens.next() {
        Some(Token {
            kind: TokenKind::Name(name),
            ..
        }) => name,
        _ => todo!("unknown token kind"),
    }
}

fn expect(tokens: &mut Peekable<IntoIter<Token>>, expected_kind: TokenKind) {
    match tokens.next() {
        Some(token) if token.kind == expected_kind => {}
        _ => todo!("missing expected"),
    };
}
