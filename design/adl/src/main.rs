fn main() {
    let input = r#"#ffffff"#;

    let tokens = adl::tokenizer::tokenize(input);

    for token in &tokens {
        println!("{token:?}");
    }

    println!("{} tokens", tokens.len());
}
