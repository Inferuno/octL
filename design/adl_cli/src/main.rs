//!The adl command

#![warn(missing_docs)]

mod drawer;
mod new;
mod run;

fn main() {
    let mut command = std::env::args();

    match command.nth(1).as_deref() {
        Some("help") | None => println!("help"),
        Some("run") => run::run(command.next().expect("no file was given")),
        Some("new") => match command.next() {
            Some(name) => {
                if let Err(error) = new::new(&name) {
                    println!("Couldn't make {name}: {error}")
                }
            }
            None => println!("Missing a name. Try `adl new hi_app`"),
        },

        Some(other) => println!("unknown command, {other}"),
    };
}
