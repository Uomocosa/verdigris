/// The variable part of a mana cost: {X}, {Y} or {Z} when a card prints them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VariableName {
    X,
    Y,
    Z,
}
