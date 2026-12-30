use macroquad::prelude::*;

use crate::{GAME_HEIGHT, GAME_WIDTH, app::Game, utils::color};

const BACKGROUND: Color = color!("#f0f0f0");

const BOARD_SIZE: f32 = 200.0;
const CELL_SIZE: f32 = BOARD_SIZE / 9.0;
const BOARD_X: f32 = (GAME_WIDTH - BOARD_SIZE) / 2.0;
const BOARD_Y: f32 = (GAME_HEIGHT - BOARD_SIZE) / 2.0;

const OUTER_BOARD: Color = color!("#000");
const MAIN_BOARD: Color = color!("#f00");
const CELL_BOARD: Color = color!("#00f");

#[derive(Clone, Copy)]
enum Cell {
    Empty,
    X,
    O,
}

#[derive(Clone, Copy)]

enum State {
    Playing,
    Won(Cell),
    Draw,
}

pub struct TicTacToePlus {
    boards: [[Cell; 9]; 9],
    board_states: [State; 9],
    current_player: Cell,
    active_board: Option<usize>,
    state: State,
}

impl TicTacToePlus {
    fn draw_board(&self) {
        for i in [1, 2, 4, 5, 7, 8, 3, 6, 0, 9] {
            let x = BOARD_X + i as f32 * CELL_SIZE;
            let y = BOARD_Y + i as f32 * CELL_SIZE;
            let (width, color) = match i {
                0 | 9 => (3.0, OUTER_BOARD),
                i if i % 3 == 0 => (2.0, MAIN_BOARD),
                _ => (1.0, CELL_BOARD),
            };

            draw_line(
                x,
                BOARD_Y - width / 2.0,
                x,
                BOARD_Y + BOARD_SIZE + width / 2.0,
                width,
                color,
            );
            draw_line(
                BOARD_X - width / 2.0,
                y,
                BOARD_X + BOARD_SIZE + width / 2.0,
                y,
                width,
                color,
            );
        }
    }
}

impl Default for TicTacToePlus {
    fn default() -> Self {
        Self {
            boards: [[Cell::Empty; 9]; 9],
            board_states: [State::Playing; 9],
            current_player: Cell::X,
            active_board: None,
            state: State::Playing,
        }
    }
}

impl Game for TicTacToePlus {
    fn new() -> Self {
        Self::default()
    }

    fn name() -> &'static str {
        "Tic Tac Toe +"
    }

    fn update(&mut self, _delta: f32) -> bool {
        is_key_pressed(KeyCode::Escape)
    }

    fn draw(&self) {
        clear_background(BACKGROUND);
        self.draw_board();
    }
}
