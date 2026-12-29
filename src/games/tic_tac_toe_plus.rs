use macroquad::prelude::*;

use crate::app::Game;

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
        false
    }

    fn draw(&self) {}
}
