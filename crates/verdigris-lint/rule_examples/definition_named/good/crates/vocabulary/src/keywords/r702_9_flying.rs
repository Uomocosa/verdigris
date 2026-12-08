use crate::events;
use crate::logic;
use crate::ATTACK;

pub fn flying_trigger() -> logic::Definition<events::Attack> {
    ATTACK
}
