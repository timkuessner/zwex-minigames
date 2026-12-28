use macroquad::prelude::*;

use crate::app::Game;

pub struct Test;

impl Game for Test {
    fn new() -> Self {
        Self {}
    }

    fn name() -> &'static str {
        "Test"
    }

    fn update(&mut self, _delta: f32) -> bool {
        is_key_pressed(KeyCode::Escape)
    }

    fn draw(&self) {
        draw_text(Self::name(), 24.0, 35.0, 24.0, WHITE);
    }
}
