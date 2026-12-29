pub mod game2048;
pub mod snake;

use crate::app::GameInfo;

pub fn all() -> Vec<GameInfo> {
    vec![
        GameInfo::of::<snake::Snake>(),
        GameInfo::of::<game2048::Game2048>(),
    ]
}
