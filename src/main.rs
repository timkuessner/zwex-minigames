use display_info::DisplayInfo;
use macroquad::prelude::*;

const GAME_WIDTH: u32 = 320;
const GAME_HEIGHT: u32 = 240;

const GAME_ASPECT: f32 = 4.0 / 3.0;
const SCREEN_USAGE: f32 = 0.8;

fn window_conf() -> Conf {
    let display = DisplayInfo::all().unwrap().into_iter().next().unwrap();

    let max_width = display.width as f32 * SCREEN_USAGE;
    let max_height = display.height as f32 * SCREEN_USAGE;

    let width = max_width.min(max_height * GAME_ASPECT);
    let height = width / GAME_ASPECT;

    Conf {
        window_title: "minigames".to_owned(),
        window_width: width as i32,
        window_height: height as i32,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let target = render_target(GAME_WIDTH, GAME_HEIGHT);

    target.texture.set_filter(FilterMode::Nearest);

    let camera = Camera2D {
        render_target: Some(target.clone()),
        ..Camera2D::from_display_rect(Rect::new(0.0, 0.0, GAME_WIDTH as f32, GAME_HEIGHT as f32))
    };

    loop {
        set_camera(&camera);

        clear_background(BLACK);

        draw_text("Hello, world!", 160.0, 60.0, 20.0, WHITE);

        draw_rectangle(160.0, 120.0, 40.0, 40.0, RED);

        set_default_camera();

        clear_background(BLACK);

        draw_texture_ex(
            &target.texture,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(screen_width(), screen_height())),
                flip_y: true,
                ..Default::default()
            },
        );

        next_frame().await;
    }
}
