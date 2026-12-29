use macroquad::prelude::*;
use macroquad::rand;

use crate::app::Game;
use crate::storage;
use crate::utils::color;
use crate::utils::draw_centered;

const SIZE: usize = 4;
const TILE: f32 = 48.0;
const GAP: f32 = 4.0;
const BOARD_SIZE: f32 = SIZE as f32 * TILE + (SIZE as f32 + 1.0) * GAP;
const BOARD_X: f32 = (320.0 - BOARD_SIZE + TILE + GAP) / 2.0;
const BOARD_Y: f32 = 26.0;
const WIN_SCORE: u32 = 262140;

const BACKGROUND: Color = color!("#181820");
const BOARD: Color = color!("#313244");
const EMPTY: Color = color!("#45475a");
const OVERLAY: Color = Color::new(0.05, 0.05, 0.08, 0.85);

const TEXT: Color = color!("#eee8dc");
const HINT_TEXT: Color = color!("#8c8faa");
const LIGHT_TEXT: Color = color!("#ffffff");
const DARK_TEXT: Color = color!("#2d2832");

type Direction = fn(usize, usize) -> (usize, usize);

#[derive(Clone, Copy, PartialEq)]
enum State {
    Playing,
    Won,
    Lost,
}

pub struct Game2048 {
    grid: [[u32; SIZE]; SIZE],
    state: State,
    score: u32,
    best: u32,
}

fn tile_style(value: u32) -> (&'static str, Color, Color, u16) {
    match value {
        0 => ("", EMPTY, DARK_TEXT, 16),
        2 => ("2", color!("#fff4d6"), DARK_TEXT, 16),
        4 => ("4", color!("#ffe6a3"), DARK_TEXT, 16),
        8 => ("8", color!("#ffd173"), DARK_TEXT, 16),
        16 => ("16", color!("#ffb454"), DARK_TEXT, 16),
        32 => ("32", color!("#ff9248"), DARK_TEXT, 16),
        64 => ("64", color!("#fb6f4b"), DARK_TEXT, 16),
        128 => ("128", color!("#f05059"), LIGHT_TEXT, 8),
        256 => ("256", color!("#d93b6b"), LIGHT_TEXT, 8),
        512 => ("512", color!("#bd2f7c"), LIGHT_TEXT, 8),
        1024 => ("1024", color!("#9e2a89"), LIGHT_TEXT, 8),
        2048 => ("2048", color!("#7f2a91"), LIGHT_TEXT, 8),
        4096 => ("4096", color!("#662d9a"), LIGHT_TEXT, 8),
        8192 => ("8192", color!("#5234a6"), LIGHT_TEXT, 8),
        16384 => ("16384", color!("#3f44b5"), LIGHT_TEXT, 8),
        32768 => ("32768", color!("#2f5fc4"), LIGHT_TEXT, 8),
        65536 => ("65536", color!("#1f86c9"), LIGHT_TEXT, 8),
        131072 => ("131072", color!("#ffd700"), DARK_TEXT, 8),
        _ => ("?", color!("#000000"), LIGHT_TEXT, 8),
    }
}

fn slide_row(row: [u32; SIZE]) -> ([u32; SIZE], u32) {
    let mut result = [0; SIZE];
    let mut next = 0;
    let mut can_merge = false;
    let mut points = 0;

    for value in row {
        if value == 0 {
            continue;
        }

        if can_merge && result[next - 1] == value {
            result[next - 1] *= 2;
            points += result[next - 1];
            can_merge = false;
        } else {
            result[next] = value;
            next += 1;
            can_merge = true;
        }
    }

    (result, points)
}

fn pressed_direction() -> Option<Direction> {
    let pressed = |a, b| is_key_pressed(a) || is_key_pressed(b);

    if pressed(KeyCode::Up, KeyCode::W) {
        Some(|line, i| (i, line))
    } else if pressed(KeyCode::Left, KeyCode::A) {
        Some(|line, i| (line, i))
    } else if pressed(KeyCode::Down, KeyCode::S) {
        Some(|line, i| (SIZE - 1 - i, line))
    } else if pressed(KeyCode::Right, KeyCode::D) {
        Some(|line, i| (line, SIZE - 1 - i))
    } else {
        None
    }
}

impl Game2048 {
    fn reset(&mut self) {
        self.grid = [[0; SIZE]; SIZE];
        self.state = State::Playing;
        self.score = 0;
        self.spawn_tile();
        self.spawn_tile();
    }

    fn spawn_tile(&mut self) {
        let mut free = [(0, 0); SIZE * SIZE];
        let mut count = 0;

        for row in 0..SIZE {
            for col in 0..SIZE {
                if self.grid[row][col] == 0 {
                    free[count] = (row, col);
                    count += 1;
                }
            }
        }

        if count == 0 {
            return;
        }

        let (row, col) = free[rand::gen_range(0, count)];
        self.grid[row][col] = if rand::gen_range(0, 10) == 0 { 4 } else { 2 };
    }

    fn slide(&mut self, cell: Direction) {
        let old = self.grid;
        let mut points = 0;

        for line in 0..SIZE {
            let mut values = [0; SIZE];

            for i in 0..SIZE {
                let (row, col) = cell(line, i);
                values[i] = self.grid[row][col];
            }

            let (values, gained) = slide_row(values);
            points += gained;

            for i in 0..SIZE {
                let (row, col) = cell(line, i);
                self.grid[row][col] = values[i];
            }
        }

        if self.grid == old {
            return;
        }

        if points > 0 {
            self.add_score(points);
        }
        self.spawn_tile();

        if self.score >= WIN_SCORE {
            self.state = State::Won;
        } else if !self.can_move() {
            self.state = State::Lost;
        }
    }

    fn add_score(&mut self, points: u32) {
        self.score += points;

        if self.score > self.best {
            self.best = self.score;
            storage::save_score("2048", self.best);
        }
    }

    fn can_move(&self) -> bool {
        for row in 0..SIZE {
            for col in 0..SIZE {
                let value = self.grid[row][col];

                if value == 0
                    || (col + 1 < SIZE && self.grid[row][col + 1] == value)
                    || (row + 1 < SIZE && self.grid[row + 1][col] == value)
                {
                    return true;
                }
            }
        }

        false
    }
}

impl Default for Game2048 {
    fn default() -> Self {
        let mut game = Self {
            grid: [[0; SIZE]; SIZE],
            state: State::Playing,
            score: 0,
            best: 0,
        };

        game.spawn_tile();
        game.spawn_tile();
        game
    }
}
impl Game for Game2048 {
    fn new() -> Self {
        rand::srand(macroquad::miniquad::date::now() as u64);

        Self {
            best: storage::load_score("2048"),
            ..Self::default()
        }
    }

    fn name() -> &'static str {
        "2048"
    }

    fn update(&mut self, _delta: f32) -> bool {
        if is_key_pressed(KeyCode::Escape) {
            return true;
        }

        match self.state {
            State::Playing => {
                if is_key_pressed(KeyCode::R) {
                    self.reset();
                }
                if let Some(direction) = pressed_direction() {
                    self.slide(direction);
                }
            }
            State::Won | State::Lost => {
                if is_key_pressed(KeyCode::Enter) {
                    self.reset();
                    self.state = State::Playing;
                }
            }
        }

        false
    }

    fn draw(&self) {
        clear_background(BACKGROUND);

        draw_rectangle(BOARD_X, BOARD_Y, BOARD_SIZE, BOARD_SIZE, BOARD);

        for row in 0..SIZE {
            for col in 0..SIZE {
                let x = BOARD_X + GAP + col as f32 * (TILE + GAP);
                let y = BOARD_Y + GAP + row as f32 * (TILE + GAP);

                let (label, background, text_color, size) = tile_style(self.grid[row][col]);

                draw_rectangle(x, y, TILE, TILE, background);

                if !label.is_empty() {
                    let dims = measure_text(label, None, size, 1.0);

                    draw_text(
                        label,
                        (x + (TILE - dims.width) / 2.0).round(),
                        (y + (TILE + dims.offset_y) / 2.0).round(),
                        size as f32,
                        text_color,
                    );
                }
            }
        }

        if self.state != State::Playing {
            draw_rectangle(BOARD_X, BOARD_Y, BOARD_SIZE, BOARD_SIZE, OVERLAY);
        } else {
            draw_text("R RESET", 3.0, 104.0, 8.0, HINT_TEXT);
            draw_text("ESC MENU", 3.0, 124.0, 8.0, HINT_TEXT);
        }

        draw_centered("2048", 25.0, 24, TEXT);

        draw_text("SCORE", 3.0, 40.0, 8.0, TEXT);
        draw_text(format!("{}", self.score), 3.0, 52.0, 8.0, TEXT);
        draw_text("BEST", 3.0, 72.0, 8.0, TEXT);
        draw_text(format!("{}", self.best), 3.0, 84.0, 8.0, TEXT);

        let (title, hint) = match self.state {
            State::Playing => return,
            State::Lost => ("GAME OVER", "ENTER  RETRY"),
            State::Won => ("YOU WIN!", "ENTER  PLAY AGAIN"),
        };

        draw_centered(title, 118.0, 16, TEXT);
        draw_centered(hint, 136.0, 8, TEXT);
        draw_centered("ESC  MENU", 150.0, 8, TEXT);
    }
}
