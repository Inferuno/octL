fn main() {
    let input = r#"
/// The first box
hi: box [
    text: "https://rust-lang.org", // not a comment in there
    // text: "gone",
]
// the end"#;

    for token in adl::tokenizer::tokenize(input) {
        println!("{token:?}");
    }
}
