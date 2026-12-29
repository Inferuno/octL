fn main() {
    let result = adl::tokenizer::tokenize("ADL 1.0\nhi: @ box ^ [ text: \"oops");

    for token in &result.tokens {
        println!("{token:?}");
    }

    for error in &result.errors {
        println!("ERROR {error:?}");
    }
}
