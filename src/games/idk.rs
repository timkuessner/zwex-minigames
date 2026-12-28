use macroquad::prelude::*;

use crate::app::Game;

pub struct Idk;

impl Game for Idk {
    fn new() -> Self {
        Self {}
    }

    fn name() -> &'static str {
        "IDK"
    }

    fn update(&mut self, _delta: f32) -> bool {
        is_key_pressed(KeyCode::Escape)
    }

    fn draw(&self) {
        draw_text(Self::name(), 24.0, 35.0, 24.0, WHITE);
    }
}
