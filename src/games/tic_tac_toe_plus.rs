use macroquad::prelude::*;

use crate::{
    GAME_HEIGHT, GAME_WIDTH,
    app::Game,
    utils::{color, draw_centered},
};

const BOARD_SIZE: f32 = 200.0;
const CELL_SIZE: f32 = BOARD_SIZE / 9.0;
const BOARD_X: f32 = (GAME_WIDTH - BOARD_SIZE) / 2.0;
const BOARD_Y: f32 = (GAME_HEIGHT - BOARD_SIZE) / 2.0;

const BACKGROUND: Color = color!("#2f4f3e");
const OUTER_BOARD: Color = color!("#f5f5ef");
const MAIN_BOARD: Color = color!("#d9ddd2");
const CELL_BOARD: Color = color!("#6f8a7c");
const HIGHLIGH_BOARD: Color = color!("#3d634f");
const X_COLOR: Color = color!("#ffe08a");
const O_COLOR: Color = color!("#a8d8ff");
const MOUSE: Color = color!("#ffffff");

#[derive(Clone, Copy, PartialEq)]
enum Cell {
    Empty,
    X,
    O,
}

#[derive(Clone, Copy, PartialEq)]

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
    mouse: Vec2,
}

fn cell_pos(b: usize, c: usize) -> Vec2 {
    vec2(
        BOARD_X + ((b % 3) * 3 + c % 3) as f32 * CELL_SIZE,
        BOARD_Y + ((b / 3) * 3 + c / 3) as f32 * CELL_SIZE,
    )
}

fn draw_mark(cell: Cell, pos: Vec2, size: f32, pad: f32, thickness: f32, alpha: f32) {
    let (x, y, far) = (pos.x, pos.y, size - pad);

    match cell {
        Cell::X => {
            let color = Color {
                a: alpha,
                ..X_COLOR
            };
            draw_line(x + pad, y + pad, x + far, y + far, thickness, color);
            draw_line(x + far, y + pad, x + pad, y + far, thickness, color);
        }
        Cell::O => {
            let color = Color {
                a: alpha,
                ..O_COLOR
            };
            draw_circle_lines(
                x + size / 2.0,
                y + size / 2.0,
                size / 2.0 - pad,
                thickness,
                color,
            );
        }
        Cell::Empty => {}
    }
}

fn virtual_mouse() -> Vec2 {
    let scale = (screen_width() / GAME_WIDTH).min(screen_height() / GAME_HEIGHT);
    let offset =
        (vec2(screen_width(), screen_height()) - vec2(GAME_WIDTH, GAME_HEIGHT) * scale) / 2.0;
    (Vec2::from(mouse_position()) - offset) / scale
}

const LINES: [[usize; 3]; 8] = [
    [0, 1, 2],
    [3, 4, 5],
    [6, 7, 8],
    [0, 3, 6],
    [1, 4, 7],
    [2, 5, 8],
    [0, 4, 8],
    [2, 4, 6],
];

fn winner(cells: &[Cell; 9]) -> Option<Cell> {
    LINES
        .iter()
        .find(|&&[a, b, c]| cells[a] != Cell::Empty && cells[a] == cells[b] && cells[b] == cells[c])
        .map(|line| cells[line[0]])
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

    fn draw_marks(&self) {
        for (b, board) in self.boards.iter().enumerate() {
            for (c, &cell) in board.iter().enumerate() {
                draw_mark(cell, cell_pos(b, c), CELL_SIZE, 5.0, 2.0, 1.0);
            }
            if let State::Won(player) = self.board_states[b] {
                draw_mark(player, cell_pos(b, 0), CELL_SIZE * 3.0, 8.0, 3.0, 1.0);
            }
        }
        if let Some((b, c)) = self.hovered() {
            draw_mark(
                self.current_player,
                cell_pos(b, c),
                CELL_SIZE,
                5.0,
                2.0,
                0.4,
            );
        }
    }

    fn can_play_board(&self, b: usize) -> bool {
        self.state == State::Playing
            && self.board_states[b] == State::Playing
            && self.active_board.is_none_or(|active| active == b)
    }

    fn hovered(&self) -> Option<(usize, usize)> {
        let local = (self.mouse - vec2(BOARD_X, BOARD_Y)) / CELL_SIZE;
        if local.x < 0.0 || local.y < 0.0 || local.x >= 9.0 || local.y >= 9.0 {
            return None;
        }

        let (col, row) = (local.x as usize, local.y as usize);
        let b = (row / 3) * 3 + col / 3;
        let c = (row % 3) * 3 + col % 3;

        (self.can_play_board(b) && self.boards[b][c] == Cell::Empty).then_some((b, c))
    }

    fn draw_highlight(&self) {
        for b in 0..9 {
            if self.can_play_board(b) {
                let pos = cell_pos(b, 0);
                let size = BOARD_SIZE / 3.0;
                draw_rectangle(pos.x, pos.y, size, size, HIGHLIGH_BOARD);
            }
        }
    }

    fn play(&mut self, b: usize, c: usize) {
        let player = self.current_player;
        self.boards[b][c] = player;
        self.current_player = if player == Cell::X { Cell::O } else { Cell::X };

        if winner(&self.boards[b]).is_some() {
            self.board_states[b] = State::Won(player);
        } else if self.boards[b].iter().all(|&cell| cell != Cell::Empty) {
            self.board_states[b] = State::Draw;
        }

        let big = self.board_states.map(|s| match s {
            State::Won(p) => p,
            _ => Cell::Empty,
        });

        if winner(&big).is_some() {
            self.state = State::Won(player);
        } else if self.board_states.iter().all(|s| *s != State::Playing) {
            self.state = State::Draw;
        }

        self.active_board = (self.board_states[c] == State::Playing).then_some(c);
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
            mouse: Vec2::new(GAME_HEIGHT / 2.0, GAME_WIDTH / 2.0),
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
        if is_key_pressed(KeyCode::Escape) {
            return true;
        }

        if (is_key_pressed(KeyCode::R) && self.state == State::Playing)
            || (is_key_pressed(KeyCode::Enter) && self.state != State::Playing)
        {
            *self = Self::default();
        }

        self.mouse = virtual_mouse();

        if is_mouse_button_pressed(MouseButton::Left)
            && let Some((b, c)) = self.hovered()
        {
            self.play(b, c);
        }

        false
    }

    fn draw(&self) {
        clear_background(BACKGROUND);
        self.draw_highlight();
        self.draw_board();
        self.draw_marks();

        draw_circle(self.mouse.x, self.mouse.y, 2.0, MOUSE);

        let (title, hint) = match self.state {
            State::Playing => return,
            State::Won(Cell::X) => ("X WINS!", "ENTER  PLAY AGAIN"),
            State::Won(Cell::O) => ("O WINS!", "ENTER  PLAY AGAIN"),
            State::Won(Cell::Empty) => unreachable!("an empty cell cannot win"),
            State::Draw => ("DRAW", "ENTER  RETRY"),
        };

        draw_rectangle(70.0, 90.0, 180.0, 70.0, OUTER_BOARD);
        draw_rectangle(73.0, 93.0, 174.0, 64.0, BACKGROUND);

        draw_centered(title, 118.0, 16, OUTER_BOARD);
        draw_centered(hint, 136.0, 8, OUTER_BOARD);
        draw_centered("ESC  MENU", 150.0, 8, OUTER_BOARD);
    }
}
