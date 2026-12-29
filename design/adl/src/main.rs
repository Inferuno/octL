fn main() {
    let input = r#"3.3"#;

    let tokens = adl::tokenizer::tokenize(input);

    for token in &tokens {
        println!("{token:?}");
    }

    println!("{} tokens", tokens.len());
}
