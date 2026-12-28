use crate::logic;

#[must_use]
pub const fn reveal_companion(condition: logic::Condition) -> logic::RevealCompanion {
    logic::RevealCompanion { condition }
}
