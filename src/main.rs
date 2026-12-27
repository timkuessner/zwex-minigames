use macroquad::prelude::*;

const WINDOW_WIDTH: i32 = 1200;
const WINDOW_HEIGHT: i32 = 900;

fn window_conf() -> Conf {
    Conf {
        window_title: "minigames".to_owned(),
        window_width: WINDOW_WIDTH,
        window_height: WINDOW_HEIGHT,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    loop {
        clear_background(BLACK);

        draw_text("Hello, world!", 500.0, 450.0, 40.0, WHITE);

        next_frame().await;
    }
}
