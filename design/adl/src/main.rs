fn main() {
    let result = adl::tokenizer::tokenize("hi: @ box ^ [ text: \"oops");

    for token in &result.tokens {
        println!("{token:?}");
    }

    for error in &result.errors {
        println!("ERROR {error:?}");
    }
}
