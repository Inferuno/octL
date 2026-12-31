//!The adl command

#![warn(missing_docs)]

mod drawer;
mod run;

fn main() {
    let mut command = std::env::args();

    match command.nth(1).as_deref() {
        Some("help") | None => println!("help"),
        Some("run") => run::run(std::env::args().nth(2).expect("no file was given")),
        Some("new") => println!("new"),
        Some(other) => println!("unknown command, {other}"),
    };
}
