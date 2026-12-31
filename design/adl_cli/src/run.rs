use adl_compiler::parser::File;
use minifb::{Key, Window, WindowOptions};

use crate::drawer::draw_rect;

const WIDTH: usize = 640;
const HEIGHT: usize = 320;

pub fn run(path: String) {
    let mut buffer: Vec<u32> = vec![0xFFFFFF; WIDTH * HEIGHT];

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
                let mut did_error = false;

                let tokenized = adl_compiler::tokenizer::tokenize(&text);
                for error in tokenized.errors {
                    println!("{error:?}");
                    did_error = true;
                }

                let parsed = adl_compiler::parser::parse(tokenized.tokens);

                match parsed {
                    Ok(File::BoxNode(node)) => {
                        buffer.fill(0xFFFFFF);
                        crate::drawer::draw_box(&mut buffer, WIDTH, HEIGHT, node);
                    }

                    Ok(File::App(_)) => {
                        buffer.fill(0xFFFFFF);
                    }

                    Err(problem) => {
                        println!("{problem:?}");
                        did_error = true;
                    }
                }

                if did_error {
                    draw_rect(&mut buffer, WIDTH, 0, 0, WIDTH, 4, 0xFF0000);
                    draw_rect(&mut buffer, WIDTH, 0, 0, 4, HEIGHT, 0xFF0000);
                    draw_rect(&mut buffer, WIDTH, 0, HEIGHT - 4, WIDTH, 4, 0xFF0000);
                    draw_rect(&mut buffer, WIDTH, WIDTH - 4, 0, 4, HEIGHT, 0xFF0000);
                }

                last_text = text;
            }
        };

        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();
    }
}
