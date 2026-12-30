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

    drawer::draw_rect(&mut buffer, WIDTH, 100, 50, 200, 100, 0xC92F2F);
    drawer::draw_rect(&mut buffer, WIDTH, 220, 100, 200, 100, 0x2F6FC9);

    while window.is_open() && !window.is_key_down(Key::Escape) {
        // We unwrap here as we want this code to exit if it fails. Real applications may want to handle this in a different way
        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();
    }
}
