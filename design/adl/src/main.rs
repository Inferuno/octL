fn main() {
    let input = r#"
/// A chat with one message
chat: column, style(.colors.danger_1, pill) [
    // this line is gone
    message: box, align(right) [
        text: {message}, // so is this
        text_color: $colors.cream,
        picture: /cute.plane,
    ],
    link: button [ text: "https://rust-lang.org [50%]" ],
]
% // the end"#;

    let tokens = adl::tokenizer::tokenize(input);

    for token in &tokens {
        println!("{token:?}");
    }

    println!("{} tokens", tokens.len());
}
