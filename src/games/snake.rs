use std::collections::VecDeque;

use macroquad::prelude::*;
use macroquad::rand;

use crate::app::Game;
use crate::utils::color;
use crate::utils::draw_centered;

const CELL: f32 = 8.0;
const COLS: i32 = 38;
const ROWS: i32 = 25;
const BOARD_X: f32 = 8.0;
const BOARD_Y: f32 = 32.0;

const START_STEP: f32 = 0.15;
const MIN_STEP: f32 = 0.05;
const MAX_INPUTS: usize = 3;

const BACKGROUND: Color = color!("#171923");
const LIGHT_CELLS: Color = color!("#303747");
const DARK_CELLS: Color = color!("#252c3a");
const BORDER: Color = color!("#596579");
const APPLE: Color = color!("#ff6b6b");
const SNAKE: Color = color!("#75d6a5");

const TEXT_HEADER: Color = color!("#f4f1ea");
const TEXT_SCORE: Color = color!("#f4f1ea");
const TEXT_BEST_SCORE: Color = color!("#aab4c5");

const PANEL: Color = color!("#303747");
const PANEL_BORDER: Color = color!("#75d6a5");
const TEXT_PANEL: Color = color!("#f4f1ea");

type Vec2 = (i32, i32);

#[derive(PartialEq)]
enum State {
    Playing,
    Lost,
    Won,
}

pub struct Snake {
    body: VecDeque<Vec2>,
    direction: Vec2,
    inputs: VecDeque<Vec2>,
    food: Vec2,
    score: u32,
    best: u32,
    timer: f32,
    state: State,
}

impl Snake {
    pub fn reset(&mut self) {
        let (x, y) = (COLS / 2, ROWS / 2);

        self.body = VecDeque::from([(x, y), (x - 1, y), (x - 2, y)]);
        self.direction = (1, 0);
        self.inputs.clear();
        self.score = 0;
        self.timer = 0.0;
        self.state = State::Playing;

        self.spawn_food();
    }

    fn spawn_food(&mut self) {
        let free: Vec<Vec2> = (0..COLS)
            .flat_map(|x| (0..ROWS).map(move |y| (x, y)))
            .filter(|cell| !self.body.contains(cell))
            .collect();

        if free.is_empty() {
            self.state = State::Won;
        } else {
            self.food = free[rand::gen_range(0, free.len())];
        }
    }

    fn step_time(&self) -> f32 {
        (START_STEP - self.score as f32 * 0.0001).max(MIN_STEP)
    }

    fn play(&mut self, delta: f32) {
        let keys = [
            (KeyCode::Up, (0, -1)),
            (KeyCode::W, (0, -1)),
            (KeyCode::Down, (0, 1)),
            (KeyCode::S, (0, 1)),
            (KeyCode::Left, (-1, 0)),
            (KeyCode::A, (-1, 0)),
            (KeyCode::Right, (1, 0)),
            (KeyCode::D, (1, 0)),
        ];

        let mut pressed = Vec::new();

        for (key, direction) in keys {
            if is_key_pressed(key) && !pressed.contains(&direction) {
                pressed.push(direction);
            }
        }

        if pressed.len() == 1 {
            let next = pressed[0];

            let previous = self.inputs.back().copied().unwrap_or(self.direction);

            if self.inputs.len() < MAX_INPUTS
                && next != previous
                && next != (-previous.0, -previous.1)
            {
                self.inputs.push_back(next);
            }
        }

        self.timer += delta.min(0.1);

        if self.timer >= self.step_time() {
            self.timer -= self.step_time();

            if let Some(direction) = self.inputs.pop_front() {
                self.direction = direction;
            }

            let (x, y) = self.body[0];
            let head = (x + self.direction.0, y + self.direction.1);
            let eating = head == self.food;

            if !eating {
                self.body.pop_back();
            }

            if head.0 < 0
                || head.0 >= COLS
                || head.1 < 0
                || head.1 >= ROWS
                || self.body.contains(&head)
            {
                self.state = State::Lost;
                return;
            }

            self.body.push_front(head);

            if eating {
                self.score += 10;
                self.best = self.best.max(self.score);
                self.spawn_food();
            }
        }
    }
}

fn cell_pos((x, y): Vec2) -> (f32, f32) {
    (BOARD_X + x as f32 * CELL, BOARD_Y + y as f32 * CELL)
}

impl Default for Snake {
    fn default() -> Self {
        let (x, y) = (COLS / 2, ROWS / 2);

        let mut game = Self {
            body: VecDeque::from([(x, y), (x - 1, y), (x - 2, y)]),
            direction: (1, 0),
            inputs: VecDeque::new(),
            food: (0, 0),
            score: 0,
            best: 0,
            timer: 0.0,
            state: State::Playing,
        };

        game.spawn_food();
        game
    }
}

impl Game for Snake {
    fn new() -> Self {
        rand::srand(macroquad::miniquad::date::now() as u64);

        Self::default()
    }

    fn name() -> &'static str {
        "Snake"
    }

    fn update(&mut self, delta: f32) -> bool {
        match self.state {
            State::Playing => {
                self.play(delta);
            }
            State::Lost | State::Won => {
                if is_key_pressed(KeyCode::Escape) {
                    return true;
                } else if is_key_pressed(KeyCode::Enter) {
                    self.reset();
                }
            }
        }

        false
    }

    fn draw(&self) {
        clear_background(BACKGROUND);

        draw_text("SNAKE", 8.0, 22.0, 16.0, TEXT_HEADER);
        draw_text(
            &format!("SCORE {:04}", self.score),
            232.0,
            14.0,
            8.0,
            TEXT_SCORE,
        );
        draw_text(
            &format!("BEST  {:04}", self.best),
            232.0,
            25.0,
            8.0,
            TEXT_BEST_SCORE,
        );

        for x in 0..COLS {
            for y in 0..ROWS {
                let (px, py) = cell_pos((x, y));
                if (x + y) % 2 == 0 {
                    draw_rectangle(px, py, CELL, CELL, DARK_CELLS);
                } else {
                    draw_rectangle(px, py, CELL, CELL, LIGHT_CELLS);
                }
            }
        }

        let (w, h) = (COLS as f32 * CELL, ROWS as f32 * CELL);
        draw_rectangle(BOARD_X - 3.0, BOARD_Y - 3.0, w + 6.0, 2.0, BORDER);
        draw_rectangle(BOARD_X - 3.0, BOARD_Y + h + 1.0, w + 6.0, 2.0, BORDER);
        draw_rectangle(BOARD_X - 3.0, BOARD_Y - 3.0, 2.0, h + 6.0, BORDER);
        draw_rectangle(BOARD_X + w + 1.0, BOARD_Y - 3.0, 2.0, h + 6.0, BORDER);

        let (fx, fy) = cell_pos(self.food);
        draw_rectangle(fx + 1.0, fy + 1.0, CELL - 2.0, CELL - 2.0, APPLE);

        for (_, &cell) in self.body.iter().enumerate() {
            let (px, py) = cell_pos(cell);
            draw_rectangle(px + 1.0, py + 1.0, CELL - 2.0, CELL - 2.0, SNAKE);
        }

        let (title, hint) = match self.state {
            State::Playing => return,
            State::Lost => ("GAME OVER", "ENTER  RETRY"),
            State::Won => ("YOU WIN!", "ENTER  PLAY AGAIN"),
        };

        draw_rectangle(70.0, 90.0, 180.0, 70.0, PANEL_BORDER);
        draw_rectangle(73.0, 93.0, 174.0, 64.0, PANEL);

        draw_centered(title, 118.0, 16, TEXT_PANEL);
        draw_centered(hint, 136.0, 8, TEXT_PANEL);
        draw_centered("ESC  MENU", 150.0, 8, TEXT_PANEL);
    }
}
