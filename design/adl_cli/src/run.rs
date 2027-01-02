use adl_compiler::error::{ErrorMessage, FileError, find_start, handle_error};
use adl_compiler::normalizer::{Issue, normalize};
use adl_compiler::parser::{Child, File};
use minifb::{Key, Window, WindowOptions};

use crate::drawer::draw_rect;

const WIDTH: usize = 640;
const HEIGHT: usize = 320;

pub fn run() {
    let path = match find_path() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("\x1b[31mcouldn't run the app\x1b[0m: {error}");
            return;
        }
    };

    let mut buffer: Vec<u32> = vec![0xFFFFFF; WIDTH * HEIGHT];

    if let Ok(text) = std::fs::read_to_string(&path) {
        match check_file(&text, &path) {
            None => return,
            _ => {}
        }
    }

    let mut window = Window::new(
        "Test - ESC to exit",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    )
    .unwrap_or_else(|e| {
        panic!("{}", e);
    });

    window.set_target_fps(60);

    let mut last_save = std::time::SystemTime::UNIX_EPOCH;

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let save = newest_save(std::path::Path::new("adl")).unwrap_or(last_save);

        if let Ok(text) = std::fs::read_to_string(&path) {
            if save != last_save {
                eprint!("\x1b[2J\x1b[3J\x1b[H");

                match check_file(&text, &path) {
                    Some(File::BoxNode(node)) => {
                        buffer.fill(0xFFFFFF);
                        crate::drawer::draw_node(
                            &mut buffer,
                            WIDTH,
                            HEIGHT,
                            WIDTH,
                            0,
                            HEIGHT,
                            0,
                            node,
                        );
                    }

                    Some(File::App(app)) => {
                        buffer.fill(0xFFFFFF);
                        crate::drawer::draw_box(
                            &mut buffer,
                            WIDTH,
                            WIDTH,
                            HEIGHT,
                            0,
                            0,
                            app.settings,
                        );

                        for child in app.children {
                            if let Child::Box(node) = child {
                                crate::drawer::draw_node(
                                    &mut buffer,
                                    WIDTH,
                                    HEIGHT,
                                    WIDTH,
                                    0,
                                    HEIGHT,
                                    0,
                                    *node,
                                );
                            }
                        }
                    }

                    None => {
                        draw_rect(&mut buffer, WIDTH, 0, 0, WIDTH, 4, 0xFF0000);
                        draw_rect(&mut buffer, WIDTH, 0, 0, 4, HEIGHT, 0xFF0000);
                        draw_rect(&mut buffer, WIDTH, 0, HEIGHT - 4, WIDTH, 4, 0xFF0000);
                        draw_rect(&mut buffer, WIDTH, WIDTH - 4, 0, 4, HEIGHT, 0xFF0000);
                    }
                }

                last_save = save;
            }
        };

        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();
    }
}

fn find_path() -> std::io::Result<std::path::PathBuf> {
    let mut findings = Vec::new();

    for entry in std::fs::read_dir("adl")? {
        let path = entry?.path();

        if path.extension().is_some_and(|word| word == "adl") {
            findings.push(path);
        }
    }

    match findings.len() {
        1 => Ok(findings.remove(0)),
        0 => Err(std::io::Error::other("could not find a .adl file in adl/")),
        _ => Err(std::io::Error::other("found 2 .adl files in adl/")),
    }
}

fn check_file(text: &str, path: &std::path::PathBuf) -> Option<File> {
    let mut did_error = false;

    let tokenized = adl_compiler::tokenizer::tokenize(&text);
    for error in tokenized.errors {
        let handled = handle_error(FileError::Tokenizer(error), text);

        prettify_error(handled, path, text);
        did_error = true;
    }

    match adl_compiler::parser::parse(tokenized.tokens) {
        Ok(file) => {
            if did_error {
                return None;
            }

            let file = normalize(file, &path.with_extension(""));

            match file {
                Ok(file) => Some(file),
                Err(Issue::ReadError(path, error)) => {
                    eprintln!(
                        "\x1b[1;31merror\x1b[0m: \x1b[1mcouldn't read {}\x1b[0m: \x1b[1m{error}\x1b[0m",
                        path.display()
                    );

                    None
                }
                Err(Issue::UnexpectedApp(path)) => {
                    eprintln!(
                        "\x1b[1;31merror\x1b[0m: \x1b[1mexpected a box, but found an app.\n   \x1b[1;36m-->\x1b[0m {}",
                        path.display()
                    );

                    None
                }
                Err(Issue::IncorrectName(path, found)) => {
                    eprintln!(
                        "\x1b[1;31merror\x1b[0m: \x1b[1mexpected a box named `{}`, but found `{found}`\n   \x1b[1;36m-->\x1b[0m {}",
                        path.file_stem().unwrap().to_string_lossy(),
                        path.display()
                    );

                    None
                }
                Err(Issue::FileErrors(path, file, mut errors)) => {
                    errors.sort_by_key(|error| find_start(error));
                    for error in errors {
                        let handled = handle_error(error, &file);

                        prettify_error(handled, &path, &file);
                    }

                    None
                }
            }
        }
        Err(problems) => {
            for problem in problems {
                let handled = handle_error(FileError::Parser(problem), text);

                prettify_error(handled, path, text);
            }
            None
        }
    }
}

fn prettify_error(handled: ErrorMessage, path: &std::path::PathBuf, text: &str) {
    let ErrorMessage {
        message,
        line,
        column,
        length,
        tip,
    } = handled;

    eprintln!(
        "\x1b[1;31merror\x1b[0m: \x1b[1m{message}\x1b[0m\n   \x1b[1;36m-->\x1b[0m {}:{line}",
        path.display()
    );

    // In this, the above is less lines because lines count down from the top
    if let Some(above) = line.checked_sub(2) {
        let line_ago = text.lines().nth(above).unwrap_or("");

        eprintln!("\x1b[1;36m{} |\x1b[0m {}", above + 1, line_ago);
    }

    eprintln!(
        "\x1b[1;36m{} |\x1b[0m {}",
        line,
        text.lines().nth(line - 1).unwrap_or("")
    );

    eprintln!(
        "\x1b[1;36m{} |\x1b[0m {}{}",
        " ".repeat(line.to_string().len()),
        " ".repeat(column),
        "^".repeat(length),
    );

    if let Some(tip_message) = tip {
        eprintln!(
            "\x1b[1;32mtip\x1b[0m: {}",
            tip_message
                .replace("<(<", "\x1b[3m")
                .replace(">)>", "\x1b[0m")
        )
    }

    eprintln!()
}

fn newest_save(folder: &std::path::Path) -> std::io::Result<std::time::SystemTime> {
    let mut newest = std::fs::metadata(folder)?.modified()?;

    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();

        let time = if path.is_dir() {
            newest_save(&path)?
        } else {
            std::fs::metadata(&path)?.modified()?
        };

        if time > newest {
            newest = time;
        }
    }

    Ok(newest)
}
