use crate::prelude::*;

/// 119.3. If an effect causes a player to gain life or lose life, that player’s life total is
/// adjusted accordingly.
#[definition("119.3/lose-life")]
pub fn lose_life() -> Definition<events::LoseLife> {
    events::LoseLife::happens()
}
