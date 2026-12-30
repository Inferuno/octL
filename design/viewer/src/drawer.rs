/*
Ok(
    BoxNode {
        name: "hi",
        header: Header {
            kind: Box,
            share: None,
            scroll: None,
            max_width: None,
            aspect_ratio: None,
            fit_contents: None,
            align: [],
            style: [],
        },
        settings: [
            Setting {
                name: "background_color",
                value: Color(
                    "FF0000",
                ),
            },
        ],
        children: [],
    },
)
 */

use adl::parser::Value;

pub fn draw_box(buffer: &mut [u32], screen_width: usize, screen_height: usize) {
    let path = std::env::args().nth(1).expect("no file was given");

    let text = std::fs::read_to_string(&path).expect("can't read notes.txt");

    let node = adl::parser::parse(adl::tokenizer::tokenize(&text).tokens).unwrap();

    let mut bg_color = None;

    for setting in node.settings {
        match setting.name.as_str() {
            "background_color" => {
                if let Value::Color(hex) = setting.value {
                    bg_color = Some(u32::from_str_radix(&hex, 16).unwrap());
                } else {
                    println!("bad type on background_color")
                }
            }
            _ => todo!("unknown setting"),
        }
    }

    if let Some(color) = bg_color {
        draw_rect(
            buffer,
            screen_width,
            0,
            0,
            screen_width,
            screen_height,
            color,
        );
    }
}

pub fn draw_rect(
    buffer: &mut [u32],
    screen_width: usize,
    across: usize,
    down: usize,
    width: usize,
    height: usize,
    color: u32,
) {
    for x in across..across + width {
        for y in down..down + height {
            buffer[y * screen_width + x] = color;
        }
    }
}
