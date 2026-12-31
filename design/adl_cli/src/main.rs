//!The adl command

#![warn(missing_docs)]

mod drawer;
mod new;
mod run;

fn main() {
    let mut command = std::env::args();

    match command.nth(1).as_deref() {
        Some("help") | None => println!("help"),
        Some("run") => run::run(),
        Some("new") => match command.next() {
            Some(name) => {
                if let Err(error) = new::new(&name) {
                    eprintln!("\x1b[31mcouldn't make {name}\x1b[0m: {error}")
                }
            }
            None => eprintln!("\x1b[31mMissing a name.\x1b[0m Try `adl new hi_app`"),
        },

        Some(other) => eprintln!("\x1b[31munknown command\x1b[0m, {other}"),
    };
}
