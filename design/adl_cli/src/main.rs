mod drawer;
mod run;

fn main() {
    let mut command = std::env::args();

    match command.nth(1).as_deref() {
        Some("help") | None => println!("help"),
        Some("run") => println!("run"),
        Some("new") => println!("new"),
        Some(other) => println!("unknown command, {other}"),
    };
}
