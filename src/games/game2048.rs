use macroquad::prelude::*;
use macroquad::rand;

use crate::app::Game;
use crate::utils::draw_centered;

const SIZE: usize = 4;
const TILE: f32 = 48.0;
const GAP: f32 = 4.0;
const BOARD_SIZE: f32 = SIZE as f32 * TILE + (SIZE as f32 + 1.0) * GAP;
const BOARD_X: f32 = (320.0 - BOARD_SIZE) / 2.0;
const BOARD_Y: f32 = 26.0;

const BACKGROUND: Color = BLACK;
const BOARD: Color = GRAY;
const EMPTY: Color = LIGHTGRAY;

const TEXT_HEADER: Color = WHITE;

const LIGHT_TEXT: Color = WHITE;
const DARK_TEXT: Color = BLACK;

pub struct Game2048 {
    grid: [[u32; SIZE]; SIZE],
}

fn tile_style(value: u32) -> (Color, Color, u16) {
    match value {
        0 => (EMPTY, LIGHT_TEXT, 16),
        2 => (WHITE, DARK_TEXT, 16),
        4 => (BEIGE, DARK_TEXT, 16),
        8 => (YELLOW, DARK_TEXT, 16),
        16 => (GOLD, DARK_TEXT, 16),
        32 => (ORANGE, DARK_TEXT, 16),
        64 => (PINK, DARK_TEXT, 16),
        128 => (RED, DARK_TEXT, 8),
        256 => (MAROON, DARK_TEXT, 8),
        512 => (LIME, DARK_TEXT, 8),
        1024 => (GREEN, DARK_TEXT, 8),
        2048 => (DARKGREEN, DARK_TEXT, 8),
        4096 => (SKYBLUE, DARK_TEXT, 8),
        8192 => (BLUE, DARK_TEXT, 8),
        16384 => (DARKBLUE, DARK_TEXT, 8),
        32768 => (VIOLET, DARK_TEXT, 8),
        65536 => (PURPLE, DARK_TEXT, 8),
        131072 => (DARKPURPLE, DARK_TEXT, 8),
        _ => (BLACK, DARK_TEXT, 8),
    }
}

impl Game2048 {
    fn spawn_tile(&mut self) {
        let mut free = Vec::new();

        for row in 0..SIZE {
            for col in 0..SIZE {
                if self.grid[row][col] == 0 {
                    free.push((row, col));
                }
            }
        }

        if free.is_empty() {
            return;
        }

        let (row, col) = free[rand::gen_range(0, free.len())];
        self.grid[row][col] = if rand::gen_range(0, 10) == 0 { 4 } else { 2 };
    }
}

impl Game for Game2048 {
    fn new() -> Self {
        rand::srand(macroquad::miniquad::date::now() as u64);

        let mut game = Self {
            grid: [[0; SIZE]; SIZE],
        };

        game.spawn_tile();
        game.spawn_tile();
        game
    }

    fn name() -> &'static str {
        "2048"
    }

    fn update(&mut self, _delta: f32) -> bool {
        is_key_pressed(KeyCode::Escape)
    }

    fn draw(&self) {
        clear_background(BACKGROUND);
        draw_centered("2048", 25.0, 24, TEXT_HEADER);

        draw_rectangle(BOARD_X, BOARD_Y, BOARD_SIZE, BOARD_SIZE, BOARD);

        for row in 0..SIZE {
            for col in 0..SIZE {
                let x = BOARD_X + GAP + col as f32 * (TILE + GAP);
                let y = BOARD_Y + GAP + row as f32 * (TILE + GAP);

                let value = self.grid[row][col];
                let (background, text_color, size) = tile_style(value);

                draw_rectangle(x, y, TILE, TILE, background);

                if value != 0 {
                    let text = value.to_string();
                    let dims = measure_text(&text, None, size, 1.0);

                    draw_text(
                        &text,
                        (x + (TILE - dims.width) / 2.0).round(),
                        (y + (TILE + dims.offset_y) / 2.0).round(),
                        size as f32,
                        text_color,
                    );
                }
            }
        }
    }
}
