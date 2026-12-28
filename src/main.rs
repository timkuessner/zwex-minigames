use display_info::DisplayInfo;
use macroquad::prelude::*;

mod app;
mod games;
mod storage;
mod utils;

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

    let material = load_material(
        ShaderSource::Glsl {
            vertex: include_str!("../assets/shaders/shader.vert"),
            fragment: include_str!("../assets/shaders/shader.frag"),
        },
        MaterialParams::default(),
    )
    .unwrap();

    let font = load_ttf_font_from_bytes(include_bytes!("../assets/fonts/default.ttf")).unwrap();

    set_default_font(font);

    show_mouse(false);

    let mut app = app::App::new();

    loop {
        let delta = get_frame_time();

        set_camera(&camera);
        clear_background(BLACK);

        app.update(delta);
        app.draw();

        set_default_camera();

        let scale = f32::min(
            screen_width() / GAME_WIDTH as f32,
            screen_height() / GAME_HEIGHT as f32,
        );

        let width = GAME_WIDTH as f32 * scale;
        let height = GAME_HEIGHT as f32 * scale;

        let x = (screen_width() - width) / 2.0;
        let y = (screen_height() - height) / 2.0;

        gl_use_material(&material);

        draw_texture_ex(
            &target.texture,
            x,
            y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(width, height)),
                flip_y: true,
                ..Default::default()
            },
        );

        gl_use_default_material();

        next_frame().await;
    }
}
