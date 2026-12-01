use crate::terms;
use std::hash::{Hash, Hasher};

use derive_more::{Deref, From};

#[derive(Clone, Copy, Debug, Deref, From)]
pub struct TokenDefinition(fn() -> terms::CardDefinition);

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
    pub fn definition(self) -> terms::CardDefinition { (*self)() }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::TokenDefinition;

    #[test]
    fn test_usage() {
        let soldier: fn() -> terms::CardDefinition = || terms::CardDefinition {
            name: terms::CardName::from("Soldier"),
            cost: logic::Cost::default(),
            type_line: terms::TypeLine::default(),
            power_toughness: None,
            text: Vec::new(),
        };
        let token = TokenDefinition::from(soldier);
        assert_eq!(*token.definition().name, "Soldier");
        assert_eq!(token, TokenDefinition::from(soldier));
    }
}
