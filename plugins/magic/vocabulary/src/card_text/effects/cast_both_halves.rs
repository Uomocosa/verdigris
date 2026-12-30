use crate::logic;
use crate::terms;

#[must_use]
pub const fn cast_both_halves(this: terms::This) -> logic::CastBothHalves {
    let _ = this;
    logic::CastBothHalves { functions_in: None }
}
