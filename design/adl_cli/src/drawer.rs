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

use adl_compiler::{
    layout::{BoxPlacement, partition},
    parser::{BoxNode, Child, Kind, Setting, Value},
};

pub fn draw_node(
    buffer: &mut [u32],
    screen_width: usize,
    screen_height: usize,
    width: usize,
    across: usize,
    height: usize,
    down: usize,
    node: BoxNode,
) {
    draw_box(
        buffer,
        screen_width,
        width,
        height,
        across,
        down,
        node.settings,
    );

    match node.header.kind {
        Kind::Row => {
            let mut shares = Vec::new();

            for child in &node.children {
                match child {
                    Child::Box(node) => {
                        shares.push(match node.header.share {
                            Some(Value::Number(value)) => value,
                            _ => 1.0,
                        });
                    }

                    Child::Path(_) => {}
                }
            }

            let parts = partition(width, &shares);

            for (index, child) in node.children.into_iter().enumerate() {
                match child {
                    Child::Box(node) => {
                        let BoxPlacement { start, end } = parts[index];

                        draw_node(
                            buffer,
                            screen_width,
                            screen_height,
                            end - start,
                            start + across,
                            height,
                            down,
                            *node,
                        );
                    }

                    Child::Path(_) => {}
                }
            }
        }
        Kind::Column => {
            let mut shares = Vec::new();

            for child in &node.children {
                match child {
                    Child::Box(node) => {
                        shares.push(match node.header.share {
                            Some(Value::Number(value)) => value,
                            _ => 1.0,
                        });
                    }

                    Child::Path(_) => {}
                }
            }

            let parts = partition(height, &shares);

            for (index, child) in node.children.into_iter().enumerate() {
                match child {
                    Child::Box(node) => {
                        let BoxPlacement { start, end } = parts[index];

                        draw_node(
                            buffer,
                            screen_width,
                            screen_height,
                            width,
                            across,
                            end - start,
                            start + down,
                            *node,
                        );
                    }

                    Child::Path(_) => {}
                }
            }
        }

        _ => {}
    };
}

pub fn draw_box(
    buffer: &mut [u32],
    screen_width: usize,
    width: usize,
    height: usize,
    across: usize,
    down: usize,
    settings: Vec<Setting>,
) {
    let mut bg_color = None;

    for setting in settings {
        match setting.name.as_str() {
            "background_color" => {
                if let Value::Color(hex) = setting.value {
                    bg_color = Some(u32::from_str_radix(&hex, 16).unwrap());
                } else {
                    println!("bad type on background_color")
                }
            }
            _ => println!("unknown setting"),
        }
    }

    if let Some(color) = bg_color {
        draw_rect(buffer, screen_width, across, down, width, height, color);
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
