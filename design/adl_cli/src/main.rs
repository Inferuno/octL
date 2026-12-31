//!The adl command

#![warn(missing_docs)]

mod drawer;
mod new;
mod run;

const HELP_MESSAGE: &str = "ADL's app manager, helps you create and run ADL apps.

\x1b[32mCommands:\x1b[0m
    adl new <name>     Creates a new ADL app
    adl run            Runs the ADL app and opens it in a new window
    adl init           Creates a new ADL app from your current directory (path)
    adl help           Shows this message (doofus)
";

fn main() {
    let mut command = std::env::args();

    match command.nth(1).as_deref() {
        Some("help") | None => println!("{HELP_MESSAGE}"),
        Some("run") => run::run(),
        Some("new") => match command.next() {
            Some(name) => {
                if let Err(error) = new::new(&name) {
                    eprintln!("\x1b[31mcouldn't make {name}\x1b[0m: {error}")
                }
            }
            None => eprintln!("\x1b[31mMissing a name.\x1b[0m Try `adl new hi_app`"),
        },
        Some("init") => {
            if let Err(error) = new::init() {
                eprintln!("\x1b[31mcouldn't make the app\x1b[0m: {error}")
            };
        }

        Some(other) => eprintln!("\x1b[31munknown command\x1b[0m, {other}"),
    };
}
