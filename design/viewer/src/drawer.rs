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
