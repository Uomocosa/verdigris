use crate::logic;
use std::hash::{Hash, Hasher};

use derive_more::{Deref, From};

/// 111.1.
///
/// Some effects put tokens onto the battlefield. A token is a marker used to represent any
/// permanent that isn’t represented by a card.
#[derive(Clone, Copy, Debug, Deref, From)]
pub struct TokenDefinition(fn() -> logic::CardDefinition);

#[rustfmt::skip]
impl PartialEq for TokenDefinition {
    fn eq(&self, other: &Self) -> bool { self.definition() == other.definition() }
}

impl Eq for TokenDefinition {}

#[rustfmt::skip]
impl Hash for TokenDefinition {
    fn hash<H: Hasher>(&self, state: &mut H) { self.definition().name.hash(state); }
}

#[rustfmt::skip]
impl TokenDefinition {
    #[must_use]
    pub fn definition(self) -> logic::CardDefinition { (*self)() }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::TokenDefinition;

    #[test]
    fn test_usage() {
        let soldier: fn() -> logic::CardDefinition = || {
            logic::CardDefinition::Single(logic::CardFace {
                name: terms::CardName::from("Soldier"),
                cost: logic::Cost::default(),
                stated_colors: Vec::new(),
                type_line: logic::TypeLine::default(),
                power_toughness: None,
                loyalty: None,
                text: Vec::new(),
                added_keywords: Vec::new(),
            })
        };
        let token = TokenDefinition::from(soldier);
        assert_eq!(*token.definition().name, "Soldier");
        assert_eq!(token, TokenDefinition::from(soldier));
    }
}
