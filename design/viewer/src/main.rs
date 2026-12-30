use adl::parser::File;
use minifb::{Key, Window, WindowOptions};

const WIDTH: usize = 640;
const HEIGHT: usize = 320;

mod drawer;

fn main() {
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
    let path = std::env::args().nth(1).expect("no file was given");

    while window.is_open() && !window.is_key_down(Key::Escape) {
        if let Ok(text) = std::fs::read_to_string(&path) {
            if text != last_text {
                let tokenized = adl::tokenizer::tokenize(&text);
                for error in tokenized.errors {
                    println!("{error:?}")
                }

                let parsed = adl::parser::parse(tokenized.tokens);

                match parsed {
                    Ok(File::BoxNode(node)) => {
                        buffer.fill(0xFFFFFF);
                        drawer::draw_box(&mut buffer, WIDTH, HEIGHT, node);
                    }
                    Ok(File::App(app)) => println!("{app:?}"),
                    Err(problem) => println!("{problem:?}"),
                }

                last_text = text;
            }
        };

        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();
    }
}
