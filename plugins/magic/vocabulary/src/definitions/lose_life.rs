use crate::prelude::*;

/// 119.3. If an effect causes a player to gain life or lose life, that player’s life total is
/// adjusted accordingly.
pub const LOSE_LIFE: logic::Definition<events::LoseLife> = logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("119.3/lose-life");

const fn default() -> logic::Definition {
    logic::Definition::event::<events::LoseLife>()
}
