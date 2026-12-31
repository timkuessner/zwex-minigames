use macroquad::prelude::*;

use crate::{games, utils::color};

pub const BACKGROUND: Color = color!("#251f3d");
pub const SELECTED: Color = color!("#10674f");

pub const TEXT_HEADER: Color = color!("#be3143");
pub const TEXT_SELECTED: Color = color!("#3fd9b2");
pub const TEXT_MUTED: Color = color!("#e88e34");

pub trait Game: 'static {
    fn new() -> Self
    where
        Self: Sized;

    fn name() -> &'static str
    where
        Self: Sized;

    fn update(&mut self, delta: f32) -> bool;

    fn draw(&self);
}

fn create_game<G: Game>() -> Box<dyn Game> {
    Box::new(G::new())
}

pub struct GameInfo {
    name: &'static str,
    create: fn() -> Box<dyn Game>,
}

impl GameInfo {
    pub fn of<G: Game>() -> Self {
        Self {
            name: G::name(),
            create: create_game::<G>,
        }
    }
}

enum AppState {
    Selector,
    Playing(Box<dyn Game>),
}

pub struct App {
    games: Vec<GameInfo>,
    selected: usize,
    state: AppState,
}

impl App {
    pub fn new() -> Self {
        Self {
            games: games::all(),
            selected: 0,
            state: AppState::Selector,
        }
    }

    pub fn update(&mut self, delta: f32) {
        let next_state = match &mut self.state {
            AppState::Selector => {
                let count = self.games.len();

                if count == 0 {
                    None
                } else {
                    if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
                        self.selected = (self.selected + count - 1) % count;
                    }

                    if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
                        self.selected = (self.selected + 1) % count;
                    }

                    if is_key_pressed(KeyCode::Enter) {
                        let create = self.games[self.selected].create;

                        Some(AppState::Playing(create()))
                    } else {
                        None
                    }
                }
            }

            AppState::Playing(game) => {
                if game.update(delta) {
                    Some(AppState::Selector)
                } else {
                    None
                }
            }
        };

        if let Some(state) = next_state {
            self.state = state;
        }
    }

    pub fn draw(&self) {
        match &self.state {
            AppState::Selector => self.draw_selector(),
            AppState::Playing(game) => game.draw(),
        }
    }

    fn draw_selector(&self) {
        clear_background(BACKGROUND);

        draw_text("MINIGAMES", 24.0, 35.0, 24.0, TEXT_HEADER);
        draw_text("SELECT A GAME", 26.0, 52.0, 8.0, TEXT_MUTED);

        for (index, game) in self.games.iter().enumerate() {
            let y = 85.0 + index as f32 * 27.0;
            let active = index == self.selected;

            if active {
                draw_rectangle(20.0, y - 17.0, 280.0, 24.0, SELECTED);

                draw_text(">", 29.0, y + 4.0, 16.0, TEXT_SELECTED);
            }

            draw_text(
                game.name,
                47.0,
                y + 4.0,
                16.0,
                if active { TEXT_SELECTED } else { TEXT_MUTED },
            );
        }

        draw_text("UP / DOWN  SELECT", 26.0, 210.0, 8.0, TEXT_MUTED);
        draw_text("ENTER  PLAY", 26.0, 225.0, 8.0, TEXT_MUTED);
    }
}
