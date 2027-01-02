//! Turns ADL code into an AST

use std::{iter::Peekable, vec::IntoIter};

use crate::tokenizer::{Token, TokenKind};

/// What an ADL file can contain
#[derive(Debug, PartialEq)]
pub enum File {
    /// The App box
    App(App),
    /// Any regular box
    BoxNode(BoxNode),
}

/// The top level ADL file, a box like `my_app []`
#[derive(Debug, PartialEq)]
pub struct App {
    /// The apps name
    pub name: String,
    /// The apps child
    pub children: Vec<Child>,
    /// The apps setting it could have
    pub settings: Vec<Setting>,
}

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
    pub children: Vec<Child>,
}

/// A node's header
#[derive(Debug, PartialEq)]
pub struct Header {
    /// What the kind of box it is
    pub kind: Kind,
    /// The share the box has
    pub share: Option<Value>,
    /// The scroll dir the box has
    pub scroll: Option<Value>,
    /// The max width of the box
    pub max_width: Option<Value>,
    /// The aspect ratio of the box
    pub aspect_ratio: Option<(Value, Value)>,
    /// The fit contents option of the box
    pub fit_contents: Option<FitContents>,
    /// The alignment of the box
    pub align: Vec<Value>,
    /// The style of the box
    pub style: Vec<Value>,
}

/// The fit_contents options for its value
#[derive(Debug, PartialEq)]
pub enum FitContents {
    /// Fits contents both vertically and horizontally
    Both,
    /// Fits contents on only one direction
    Only(Value),
}

/// A file path
#[derive(Debug, PartialEq)]
pub struct Path {
    /// The sub folders it is in
    pub folders: Vec<String>,
    /// The file it is/in
    pub file: String,
    /// the style to find
    pub style: Option<String>,
}

/// A single setting
#[derive(Debug, PartialEq)]
pub struct Setting {
    /// The name of the setting
    pub name: String,
    /// The value of the setting
    pub value: Value,
    /// The setting's name start pos
    pub name_start: usize,
    /// The setting's value start pos
    pub value_start: usize,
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
    /// A file path, like `/cute.warnings`
    Path(Path),
    /// An insert, like `{message}`
    Insert(String),
    /// A token, like `$tok_round`
    Token {
        /// The group a token may be placed in
        group: Option<String>,
        /// The name of that token
        name: String,
    },
}

/// What a child can be
#[derive(Debug, PartialEq)]
pub enum Child {
    /// A box in the file
    Box(Box<BoxNode>),
    /// A box in another file, like `.chat`
    Path(Path),
}

/// the box kinds there could be
// keep updated with the below match_kind function
pub const BOX_KINDS: &[&str] = &[
    "box", "button", "input", "canvas", "row", "column", "layers", "list",
];

// !!when updating this function also update box kind!! (right above)
fn match_kind(word: &str) -> Option<Kind> {
    match word {
        "box" => Some(Kind::Box),
        "button" => Some(Kind::Button),
        "input" => Some(Kind::Input),
        "canvas" => Some(Kind::Canvas),
        "row" => Some(Kind::Row),
        "column" => Some(Kind::Column),
        "layers" => Some(Kind::Layers),
        "list" => Some(Kind::List),
        _ => None,
    }
}

struct Tokens {
    tokens: Peekable<IntoIter<Token>>,
    problems: Vec<Problem>,
}

impl Tokens {
    fn expect(&mut self, expected_kind: TokenKind) -> Result<(), Problem> {
        let start = self.next_start();

        if self
            .tokens
            .next_if(|token| token.kind == expected_kind)
            .is_some()
        {
            return Ok(());
        }

        Err(Problem {
            error: ErrorKind::UnexpectedToken {
                expected: expected_kind,
                found: self.tokens.peek().map(|token| token.kind.clone()),
            },
            start,
        })
    }

    fn expect_name(&mut self) -> Result<String, Problem> {
        let start = self.next_start();

        match self.tokens.next() {
            Some(Token {
                kind: TokenKind::Name(name),
                ..
            }) => Ok(name),

            other => Err(Problem {
                error: ErrorKind::ExpectedName(other.map(|token| token.kind)),
                start,
            }),
        }
    }

    fn expect_inside(&mut self) -> Result<(Vec<Setting>, Vec<Child>), Problem> {
        let mut settings = Vec::new();
        let mut children = Vec::new();

        while matches!(
            self.tokens.peek(),
            Some(Token {
                kind: TokenKind::Name(_) | TokenKind::Dot,
                ..
            })
        ) {
            if let Err(problem) = self.expect_item(&mut children, &mut settings) {
                self.problems.push(problem);
                self.skip_to_next();
            }
        }

        Ok((settings, children))
    }

    fn expect_item(
        &mut self,
        children: &mut Vec<Child>,
        settings: &mut Vec<Setting>,
    ) -> Result<(), Problem> {
        if matches!(
            self.tokens.peek(),
            Some(Token {
                kind: TokenKind::Dot,
                ..
            })
        ) {
            children.push(Child::Path(self.expect_path()?));

            self.tokens.next_if(|token| token.kind == TokenKind::Comma);

            return Ok(());
        }

        let name_start = self.next_start();

        let name = self.expect_name()?;
        self.expect(TokenKind::Colon)?;

        let value_start: usize = self.next_start();

        if matches!(
            self.tokens.peek(),
            Some(Token {
                kind: TokenKind::Name(word),
                ..
            }) if match_kind(word).is_some()
        ) {
            children.push(Child::Box(Box::new(self.expect_box(name)?)));
        } else {
            let setting = self.expect_setting(name, name_start, value_start)?;

            if matches!(
                self.tokens.peek(),
                Some(Token {
                    kind: TokenKind::LeftBracket,
                    ..
                })
            ) {
                if let Value::Name(name) = setting.value {
                    return Err(Problem {
                        error: ErrorKind::UnknownBoxKind(name),
                        start: value_start,
                    });
                }
            }

            settings.push(setting);
        }

        self.tokens.next_if(|token| token.kind == TokenKind::Comma);

        return Ok(());
    }

    fn expect_setting(
        &mut self,
        name: String,
        name_start: usize,
        value_start: usize,
    ) -> Result<Setting, Problem> {
        let value = self.expect_value()?;

        Ok(Setting {
            name,
            value,
            name_start,
            value_start,
        })
    }

    fn expect_value(&mut self) -> Result<Value, Problem> {
        if matches!(
            self.tokens.peek(),
            Some(Token {
                kind: TokenKind::Dot | TokenKind::Slash,
                ..
            })
        ) {
            return Ok(Value::Path(self.expect_path()?));
        }

        let start = self.next_start();

        if matches!(
            self.tokens.peek(),
            Some(Token {
                kind: TokenKind::EndOfFile | TokenKind::Comma | TokenKind::RightBracket,
                ..
            })
        ) {
            return Err(Problem {
                error: ErrorKind::ExpectedValue(self.tokens.peek().map(|token| token.kind.clone())),
                start,
            });
        }

        match self.tokens.next() {
            Some(Token {
                kind: TokenKind::Text(words),
                ..
            }) => Ok(Value::Words(words)),

            Some(Token {
                kind: TokenKind::Color(color),
                ..
            }) => Ok(Value::Color(color)),

            Some(Token {
                kind: TokenKind::Number(num),
                ..
            }) => Ok(Value::Number(num)),

            Some(Token {
                kind: TokenKind::Name(name),
                ..
            }) => Ok(Value::Name(name)),

            Some(Token {
                kind: TokenKind::LeftBrace,
                ..
            }) => {
                let value = self.expect_name()?;

                self.expect(TokenKind::RightBrace)?;

                Ok(Value::Insert(value))
            }

            Some(Token {
                kind: TokenKind::Dollar,
                ..
            }) => {
                let a = self.expect_name()?;

                if self
                    .tokens
                    .next_if(|token| token.kind == TokenKind::Dot)
                    .is_some()
                {
                    let b = self.expect_name()?;

                    Ok(Value::Token {
                        group: Some(a),
                        name: b,
                    })
                } else {
                    Ok(Value::Token {
                        group: None,
                        name: a,
                    })
                }
            }

            other => Err(Problem {
                error: ErrorKind::ExpectedValue(other.map(|token| token.kind)),
                start,
            }),
        }
    }

    fn expect_header(&mut self) -> Result<Header, Problem> {
        let start = self.next_start();

        let word = self.expect_name()?;

        let Some(kind) = match_kind(&word) else {
            return Err(Problem {
                error: ErrorKind::UnknownBoxKind(word),
                start,
            });
        };

        let mut share = None;
        let mut align = Vec::new();
        let mut aspect_ratio = None;
        let mut fit_contents = None;
        let mut max_width = None;
        let mut scroll = None;
        let mut style = Vec::new();

        while self
            .tokens
            .next_if(|token| token.kind == TokenKind::Comma)
            .is_some()
        {
            let start = self.next_start();

            match self.expect_name()?.as_str() {
                // share ( 4 )
                "share" => {
                    self.expect(TokenKind::LeftParen)?;

                    share = Some(self.expect_value()?);

                    self.expect(TokenKind::RightParen)?;
                }

                // align ( left, bottom )
                "align" => {
                    self.expect(TokenKind::LeftParen)?;

                    align.push(self.expect_value()?);

                    while self
                        .tokens
                        .next_if(|token| token.kind == TokenKind::Comma)
                        .is_some()
                    {
                        align.push(self.expect_value()?);
                    }

                    self.expect(TokenKind::RightParen)?;
                }

                // aspect_ratio ( 1 : 4 )
                "aspect_ratio" => {
                    self.expect(TokenKind::LeftParen)?;

                    let a = self.expect_value()?;

                    self.expect(TokenKind::Colon)?;

                    let b = self.expect_value()?;

                    self.expect(TokenKind::RightParen)?;

                    aspect_ratio = Some((a, b));
                }

                // fit_contents ( vertical )
                "fit_contents" => {
                    fit_contents = Some(
                        if self
                            .tokens
                            .next_if(|token| token.kind == TokenKind::LeftParen)
                            .is_some()
                        {
                            let value = self.expect_value()?;
                            self.expect(TokenKind::RightParen)?;
                            FitContents::Only(value)
                        } else {
                            FitContents::Both
                        },
                    );
                }

                // max_width ( 50% )
                "max_width" => {
                    self.expect(TokenKind::LeftParen)?;

                    let value = self.expect_value()?;

                    self.expect(TokenKind::Percent)?;
                    self.expect(TokenKind::RightParen)?;

                    max_width = Some(value);
                }

                // scroll ( vertical )
                "scroll" => {
                    self.expect(TokenKind::LeftParen)?;

                    let value = self.expect_value()?;

                    self.expect(TokenKind::RightParen)?;

                    scroll = Some(value);
                }

                // style (pill, .danger)
                "style" => {
                    self.expect(TokenKind::LeftParen)?;

                    style.push(self.expect_value()?);
                    while self
                        .tokens
                        .next_if(|token| token.kind == TokenKind::Comma)
                        .is_some()
                    {
                        style.push(self.expect_value()?);
                    }

                    self.expect(TokenKind::RightParen)?;
                }

                other => {
                    return Err(Problem {
                        error: ErrorKind::UnknownHeaderWord(other.to_string()),
                        start,
                    });
                }
            }
        }

        Ok(Header {
            kind,
            share,
            align,
            aspect_ratio,
            fit_contents,
            max_width,
            scroll,
            style,
        })
    }

    fn next_start(&mut self) -> usize {
        let Some(token) = self.tokens.peek() else {
            return 0;
        };

        token.start
    }

    fn expect_path(&mut self) -> Result<Path, Problem> {
        let mut folders = Vec::new();

        let mut style = None;

        while self
            .tokens
            .next_if(|token| token.kind == TokenKind::Slash)
            .is_some()
        {
            folders.push(self.expect_name()?);
        }

        self.expect(TokenKind::Dot)?;
        let file = self.expect_name()?;

        if self
            .tokens
            .next_if(|token| token.kind == TokenKind::Dot)
            .is_some()
        {
            style = Some(self.expect_name()?);
        }

        Ok(Path {
            folders,
            file,
            style,
        })
    }

    fn expect_box(&mut self, name: String) -> Result<BoxNode, Problem> {
        let header = self.expect_header()?;

        self.expect(TokenKind::LeftBracket)?;

        let (settings, children) = self.expect_inside()?;

        self.expect(TokenKind::RightBracket)?;

        Ok(BoxNode {
            name,
            header,
            settings,
            children,
        })
    }

    fn skip_to_next(&mut self) {
        let mut depth: usize = 0;

        while let Some(token) = self.tokens.peek() {
            if token.kind == TokenKind::Comma && depth == 0 {
                self.tokens.next();
                break;
            }

            if token.kind == TokenKind::RightBracket && depth == 0 {
                break;
            }

            if token.kind == TokenKind::EndOfFile {
                break;
            }

            if token.kind == TokenKind::LeftBracket {
                depth += 1;
            }

            if token.kind == TokenKind::RightBracket {
                depth -= 1;
            }

            self.tokens.next();
        }
    }
}

/// The possible errors that the parser can hit
#[derive(Debug, PartialEq)]
pub enum ErrorKind {
    /// An unknown header words
    UnknownHeaderWord(String),
    /// An unexpected token
    UnexpectedToken {
        /// What token is expected
        expected: TokenKind,
        /// What token got found
        found: Option<TokenKind>,
    },
    /// When something expects a name but didn't get one
    ExpectedName(Option<TokenKind>),
    /// When something expects a value but didn't get one
    ExpectedValue(Option<TokenKind>),
    /// When something gets a box kind that is unknown
    UnknownBoxKind(String),
}

/// A single error
#[derive(Debug, PartialEq)]
pub struct Problem {
    /// The error itself
    pub error: ErrorKind,
    /// The character it starts at
    pub start: usize,
}

/// A fully parsed box

/// Turns a list of tokens into an adl box node
pub fn parse(mut tokens: Vec<Token>) -> Result<File, Vec<Problem>> {
    tokens.retain(|token| !matches!(token.kind, TokenKind::DocComment(_)));

    let mut tokens = Tokens {
        tokens: tokens.into_iter().peekable(),
        problems: Vec::new(),
    };

    match parse_file(&mut tokens) {
        Ok(file) if tokens.problems.is_empty() => Ok(file),
        Ok(_) => Err(tokens.problems),
        Err(problem) => {
            tokens.problems.push(problem);
            Err(tokens.problems)
        }
    }
}

fn parse_file(tokens: &mut Tokens) -> Result<File, Problem> {
    let name = tokens.expect_name()?;

    if tokens
        .tokens
        .next_if(|token| token.kind == TokenKind::Colon)
        .is_some()
    {
        let node = tokens.expect_box(name)?;

        tokens.expect(TokenKind::EndOfFile)?;

        return Ok(File::BoxNode(node));
    } else {
        tokens.expect(TokenKind::LeftBracket)?;

        let (settings, children) = tokens.expect_inside()?;

        tokens.expect(TokenKind::RightBracket)?;
        tokens.expect(TokenKind::EndOfFile)?;

        Ok(File::App(App {
            name,
            children,
            settings,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::tokenizer::tokenize;

    #[test]
    fn parse_parses_basic_tokens() {
        assert_eq!(
            parse(tokenize("hi: box []").tokens).unwrap(),
            File::BoxNode(BoxNode {
                name: "hi".to_string(),
                header: Header {
                    kind: Kind::Box,
                    share: None,
                    scroll: None,
                    align: vec![],
                    aspect_ratio: None,
                    fit_contents: None,
                    max_width: None,
                    style: vec![]
                },
                settings: vec![],
                children: vec![]
            })
        )
    }

    #[test]
    fn all_4_value_types_get_saved() {
        let file = parse(
            tokenize(
                r#"hi: box [
            text: "hi",
            padding: 14,
            gap: small,
            text_color: #c92f2f
        ]"#,
            )
            .tokens,
        )
        .unwrap();

        let File::BoxNode(node) = file else {
            panic!("expect box")
        };

        assert_eq!(node.settings.len(), 4);
        assert_eq!(node.settings[1].value, Value::Number(14.0));
    }

    #[test]
    fn every_header_word_parses() {
        let inputs = [
            "hi: box []",
            "hi: box, share(2) []",
            "hi: box, scroll(vertical) []",
            "hi: box, max_width(75%) []",
            "hi: box, aspect_ratio(16:9) []",
            "hi: box, fit_contents []",
            "hi: box, fit_contents(vertical) []",
            "hi: box, align(right) []",
            "hi: box, align(right, bottom) []",
            "hi: box, style(pill) []",
            "hi: box, style(pill, .colors.danger, /cute.colors.warning) []",
            "hi: box, share(2), align(right), style(pill) [ text: \"hi\", padding: 14, gap: small, text_color: #c92f2f, picture: /simple/icons.plane, ]",
        ];

        for input in inputs {
            parse(tokenize(input).tokens).unwrap();
        }
    }

    #[test]
    fn inserts_and_tokens_parse() {
        parse(tokenize("h: box [text: $colors.m , alt_text: {a}]").tokens).unwrap();
    }

    #[test]
    fn app_needs_its_last_bracket() {
        assert!(parse(tokenize("hi_app [").tokens).is_err());
    }

    #[test]
    fn has_a_problem() {
        assert!(
            parse(
                tokenize(
                    r#"hi: box [
    text "hi",
    gap: 5,
]"#,
                )
                .tokens,
            )
            .is_err()
        )
    }

    #[test]
    fn colon_less_box_errors_correctly() {
        assert_eq!(
            parse(tokenize("hi: box [ gap ]").tokens).unwrap_err().len(),
            1
        )
    }
}
