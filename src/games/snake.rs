use std::collections::VecDeque;

use macroquad::prelude::*;
use macroquad::rand;

use crate::app::Game;
use crate::storage;
use crate::utils::color;
use crate::utils::draw_centered;

const CELL: f32 = 8.0;
const COLS: i32 = 38;
const ROWS: i32 = 25;
const BOARD_X: f32 = 8.0;
const BOARD_Y: f32 = 32.0;

const START_STEP: f32 = 0.15;
const MIN_STEP: f32 = 0.1;
const MAX_INPUTS: usize = 3;

struct Palette {
    background: Color,
    light_cells: Color,
    dark_cells: Color,
    border: Color,
    apple: Color,
    snake: Color,
    text_header: Color,
    text_score: Color,
    text_best_score: Color,
    panel: Color,
    panel_border: Color,
    text_panel: Color,
}

const PALETTE_A: Palette = Palette {
    background: color!("#000000"),
    light_cells: color!("#161616"),
    dark_cells: color!("#0d0d0d"),
    border: color!("#5a5a5a"),
    apple: color!("#c94a4a"),
    snake: color!("#e8e8e8"),
    text_header: color!("#f2f2f2"),
    text_score: color!("#f2f2f2"),
    text_best_score: color!("#8a8a8a"),
    panel: color!("#161616"),
    panel_border: color!("#e8e8e8"),
    text_panel: color!("#f2f2f2"),
};

const PALETTE_B: Palette = Palette {
    background: color!("#07130c"),
    light_cells: color!("#173622"),
    dark_cells: color!("#102a1a"),
    border: color!("#4f7d58"),
    apple: color!("#e5484d"),
    snake: color!("#d9f2d0"),
    text_header: color!("#eef8ea"),
    text_score: color!("#eef8ea"),
    text_best_score: color!("#8fb394"),
    panel: color!("#173622"),
    panel_border: color!("#d9f2d0"),
    text_panel: color!("#eef8ea"),
};

const MAX_SCORE: u32 = ((COLS * ROWS) as u32 - 3) * 10;

fn blend_palette(a: Palette, b: Palette, t: f32) -> Palette {
    Palette {
        background: blend_color(a.background, b.background, t),
        light_cells: blend_color(a.light_cells, b.light_cells, t),
        dark_cells: blend_color(a.dark_cells, b.dark_cells, t),
        border: blend_color(a.border, b.border, t),
        apple: blend_color(a.apple, b.apple, t),
        snake: blend_color(a.snake, b.snake, t),
        text_header: blend_color(a.text_header, b.text_header, t),
        text_score: blend_color(a.text_score, b.text_score, t),
        text_best_score: blend_color(a.text_best_score, b.text_best_score, t),
        panel: blend_color(a.panel, b.panel, t),
        panel_border: blend_color(a.panel_border, b.panel_border, t),
        text_panel: blend_color(a.text_panel, b.text_panel, t),
    }
}

fn blend_color(a: Color, b: Color, t: f32) -> Color {
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

#[derive(PartialEq)]
enum State {
    Playing,
    Lost,
    Won,
}

pub struct Snake {
    body: VecDeque<IVec2>,
    direction: IVec2,
    inputs: VecDeque<IVec2>,
    food: IVec2,
    score: u32,
    best: u32,
    timer: f32,
    state: State,
}

impl Snake {
    fn reset(&mut self) {
        let (x, y) = (COLS / 2, ROWS / 2);

        self.body = VecDeque::from([IVec2::new(x, y), IVec2::new(x - 1, y), IVec2::new(x - 2, y)]);
        self.direction = IVec2::new(1, 0);
        self.inputs.clear();
        self.score = 0;
        self.timer = 0.0;
        self.state = State::Playing;

        self.spawn_food();
    }

    fn spawn_food(&mut self) {
        let free: Vec<IVec2> = (0..COLS)
            .flat_map(|x| (0..ROWS).map(move |y| IVec2::new(x, y)))
            .filter(|cell| !self.body.contains(cell))
            .collect();

        if free.is_empty() {
            self.state = State::Won;
        } else {
            self.food = free[rand::gen_range(0, free.len())];
        }
    }

    fn step_time(&self) -> f32 {
        (START_STEP - self.score as f32 * 0.00001).max(MIN_STEP)
    }

    fn play(&mut self, delta: f32) {
        let keys = [
            (KeyCode::Up, IVec2::new(0, -1)),
            (KeyCode::W, IVec2::new(0, -1)),
            (KeyCode::Down, IVec2::new(0, 1)),
            (KeyCode::S, IVec2::new(0, 1)),
            (KeyCode::Left, IVec2::new(-1, 0)),
            (KeyCode::A, IVec2::new(-1, 0)),
            (KeyCode::Right, IVec2::new(1, 0)),
            (KeyCode::D, IVec2::new(1, 0)),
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

            if self.inputs.len() < MAX_INPUTS && next != previous && next != -previous {
                self.inputs.push_back(next);
            }
        }

        self.timer += delta.min(0.1);

        if self.timer >= self.step_time() {
            self.timer -= self.step_time();

            if let Some(direction) = self.inputs.pop_front() {
                self.direction = direction;
            }

            let head = self.body[0] + self.direction;
            let eating = head == self.food;

            if !eating {
                self.body.pop_back();
            }

            if head.x < 0
                || head.x >= COLS
                || head.y < 0
                || head.y >= ROWS
                || self.body.contains(&head)
            {
                self.state = State::Lost;
                return;
            }

            self.body.push_front(head);

            if eating {
                self.score += 10;

                if self.score > self.best {
                    self.best = self.score;
                    storage::save_score("snake", self.best);
                }

                self.spawn_food();
            }
        }
    }
}

fn cell_pos(cell: IVec2) -> Vec2 {
    vec2(
        BOARD_X + cell.x as f32 * CELL,
        BOARD_Y + cell.y as f32 * CELL,
    )
}

impl Default for Snake {
    fn default() -> Self {
        let (x, y) = (COLS / 2, ROWS / 2);

        let mut game = Self {
            body: VecDeque::from([IVec2::new(x, y), IVec2::new(x - 1, y), IVec2::new(x - 2, y)]),
            direction: IVec2::new(1, 0),
            inputs: VecDeque::new(),
            food: IVec2::new(0, 0),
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

        Self {
            best: storage::load_score("snake"),
            ..Self::default()
        }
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
        let blend = (self.best as f32 / MAX_SCORE as f32).clamp(0.0, 1.0);
        let palette: Palette = blend_palette(PALETTE_A, PALETTE_B, blend);

        clear_background(palette.background);

        draw_text("SNAKE", 8.0, 22.0, 16.0, palette.text_header);
        draw_text(
            &format!("SCORE {:04}", self.score),
            232.0,
            14.0,
            8.0,
            palette.text_score,
        );
        draw_text(
            &format!("BEST  {:04}", self.best),
            232.0,
            25.0,
            8.0,
            palette.text_best_score,
        );

        for x in 0..COLS {
            for y in 0..ROWS {
                let pos = cell_pos(IVec2::new(x, y));

                let cell_color = if (x + y) % 2 == 0 {
                    palette.dark_cells
                } else {
                    palette.light_cells
                };

                draw_rectangle(pos.x, pos.y, CELL, CELL, cell_color);
            }
        }

        let (w, h) = (COLS as f32 * CELL, ROWS as f32 * CELL);
        draw_rectangle(BOARD_X - 3.0, BOARD_Y - 3.0, w + 6.0, 2.0, palette.border);
        draw_rectangle(
            BOARD_X - 3.0,
            BOARD_Y + h + 1.0,
            w + 6.0,
            2.0,
            palette.border,
        );
        draw_rectangle(BOARD_X - 3.0, BOARD_Y - 3.0, 2.0, h + 6.0, palette.border);
        draw_rectangle(
            BOARD_X + w + 1.0,
            BOARD_Y - 3.0,
            2.0,
            h + 6.0,
            palette.border,
        );

        let pos = cell_pos(self.food);
        draw_rectangle(
            pos.x + 1.0,
            pos.y + 1.0,
            CELL - 2.0,
            CELL - 2.0,
            palette.apple,
        );

        for &cell in &self.body {
            let pos = cell_pos(cell);

            draw_rectangle(
                pos.x + 1.0,
                pos.y + 1.0,
                CELL - 2.0,
                CELL - 2.0,
                palette.snake,
            );
        }

        let (title, hint) = match self.state {
            State::Playing => return,
            State::Lost => ("GAME OVER", "ENTER  RETRY"),
            State::Won => ("YOU WIN!", "ENTER  PLAY AGAIN"),
        };

        draw_rectangle(70.0, 90.0, 180.0, 70.0, palette.panel_border);
        draw_rectangle(73.0, 93.0, 174.0, 64.0, palette.panel);

        draw_centered(title, 118.0, 16, palette.text_panel);
        draw_centered(hint, 136.0, 8, palette.text_panel);
        draw_centered("ESC  MENU", 150.0, 8, palette.text_panel);
    }
}
