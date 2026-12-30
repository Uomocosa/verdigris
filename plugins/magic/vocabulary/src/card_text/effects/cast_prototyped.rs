use crate::logic;
use crate::terms;

#[must_use]
pub fn cast_prototyped(this: terms::This) -> logic::CastPrototyped {
    let _ = this;
    logic::CastPrototyped {
        cost: logic::Mana::default(),
        power_toughness: None,
    }
}
