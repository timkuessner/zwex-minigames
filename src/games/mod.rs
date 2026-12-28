pub mod idk;
pub mod snake;
pub mod test;

use crate::app::GameInfo;

pub fn all() -> Vec<GameInfo> {
    vec![
        GameInfo::of::<snake::Snake>(),
        GameInfo::of::<test::Test>(),
        GameInfo::of::<idk::Idk>(),
    ]
}
