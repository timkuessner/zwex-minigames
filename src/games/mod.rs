pub mod game2048;
pub mod snake;
pub mod tic_tac_toe_plus;

use crate::app::GameInfo;

pub fn all() -> Vec<GameInfo> {
    vec![
        GameInfo::of::<snake::Snake>(),
        GameInfo::of::<game2048::Game2048>(),
        GameInfo::of::<tic_tac_toe_plus::TicTacToePlus>(),
    ]
}
