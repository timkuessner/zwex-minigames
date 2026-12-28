use macroquad::prelude::*;

use crate::app::Game;
use crate::utils::color;
use crate::utils::draw_centered;

const BACKGROUND: Color = color!("#282725");
const TEXT: Color = color!("#eae6e0");

pub struct Game2048;

impl Game for Game2048 {
    fn new() -> Self {
        Self
    }

    fn name() -> &'static str {
        "2048"
    }

    fn update(&mut self, _delta: f32) -> bool {
        is_key_pressed(KeyCode::Escape)
    }

    fn draw(&self) {
        clear_background(BACKGROUND);
        draw_centered(Self::name(), 120.0, 16, TEXT);
    }
}
