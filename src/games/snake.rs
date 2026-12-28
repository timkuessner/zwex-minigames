use macroquad::prelude::*;

use crate::app::Game;

pub struct Snake {
    score: u32,
}

impl Game for Snake {
    fn new() -> Self {
        Self { score: 0 }
    }

    fn name() -> &'static str {
        "Snake"
    }

    fn update(&mut self, _delta: f32) -> bool {
        is_key_pressed(KeyCode::Escape)
    }

    fn draw(&self) {
        draw_text(Self::name(), 24.0, 35.0, 24.0, WHITE);

        draw_text(&format!("SCORE: {}", self.score), 26.0, 52.0, 8.0, WHITE);
    }
}
