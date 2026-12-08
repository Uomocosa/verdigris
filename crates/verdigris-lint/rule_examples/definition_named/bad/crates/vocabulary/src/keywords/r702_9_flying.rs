use crate::events;
use crate::logic;

pub fn flying_trigger() -> logic::Definition<events::Attack> {
    logic::Definition::event::<events::Attack>()
}
