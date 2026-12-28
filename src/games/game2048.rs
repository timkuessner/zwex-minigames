use macroquad::prelude::*;

use crate::app::Game;
use crate::utils::draw_centered;

const SIZE: usize = 4;
const TILE: f32 = 44.0;
const GAP: f32 = 4.0;
const BOARD_SIZE: f32 = SIZE as f32 * TILE + (SIZE as f32 + 1.0) * GAP;
const BOARD_X: f32 = (320.0 - BOARD_SIZE) / 2.0;
const BOARD_Y: f32 = 36.0;

const BACKGROUND: Color = BLACK;
const BOARD: Color = GRAY;
const EMPTY: Color = LIGHTGRAY;

const TEXT_HEADER: Color = WHITE;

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
        draw_centered("2048", 32.0, 24, TEXT_HEADER);

        draw_rectangle(BOARD_X, BOARD_Y, BOARD_SIZE, BOARD_SIZE, BOARD);

        for row in 0..SIZE {
            for col in 0..SIZE {
                let x = BOARD_X + GAP + col as f32 * (TILE + GAP);
                let y = BOARD_Y + GAP + row as f32 * (TILE + GAP);

                draw_rectangle(x, y, TILE, TILE, EMPTY);
            }
        }
    }
}
