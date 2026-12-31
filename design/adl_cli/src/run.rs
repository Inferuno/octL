use adl_compiler::parser::File;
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
        match check_file(&text) {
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

    let mut last_text = String::new();

    while window.is_open() && !window.is_key_down(Key::Escape) {
        if let Ok(text) = std::fs::read_to_string(&path) {
            if text != last_text {
                match check_file(&text) {
                    Some(File::BoxNode(node)) => {
                        buffer.fill(0xFFFFFF);
                        crate::drawer::draw_box(&mut buffer, WIDTH, HEIGHT, node.settings);
                    }

                    Some(File::App(app)) => {
                        buffer.fill(0xFFFFFF);
                        crate::drawer::draw_box(&mut buffer, WIDTH, HEIGHT, app.settings);
                    }

                    None => {
                        draw_rect(&mut buffer, WIDTH, 0, 0, WIDTH, 4, 0xFF0000);
                        draw_rect(&mut buffer, WIDTH, 0, 0, 4, HEIGHT, 0xFF0000);
                        draw_rect(&mut buffer, WIDTH, 0, HEIGHT - 4, WIDTH, 4, 0xFF0000);
                        draw_rect(&mut buffer, WIDTH, WIDTH - 4, 0, 4, HEIGHT, 0xFF0000);
                    }
                }

                last_text = text;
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

fn check_file(text: &str) -> Option<File> {
    let mut did_error = false;

    let tokenized = adl_compiler::tokenizer::tokenize(&text);
    for error in &tokenized.errors {
        println!("{error:?}");
        did_error = true;
    }

    match adl_compiler::parser::parse(tokenized.tokens) {
        Ok(file) => {
            if did_error {
                return None;
            }

            Some(file)
        }
        Err(problem) => {
            println!("{problem:?}");
            None
        }
    }
}
