use crate::terms;

/// The variable part of a mana cost: {X}, {Y} or {Z} when a card prints them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum VariableName {
    X,
    Y,
    Z,
}

/// The value of X announced as the spell was cast, as a card prints it.
///
/// 107.3m: “the value of X for that ability is the same as the value of X for that spell”.
/// Zero when no value was announced, as for a permanent put onto the battlefield without
/// being cast.
pub const X: terms::Amount = terms::Amount::ChosenVariable(VariableName::X);
