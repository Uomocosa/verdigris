use std::hash::{Hash, Hasher};

use derive_more::{Deref, From};

use crate::cards;

#[derive(Clone, Copy, Debug, Deref, From)]
pub struct TokenDefinition(fn() -> cards::CardDefinition);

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
    pub fn definition(self) -> cards::CardDefinition { (*self)() }
}

#[cfg(test)]
mod tests {
    use crate::cards;

    use super::TokenDefinition;

    #[test]
    fn test_usage() {
        let soldier: fn() -> cards::CardDefinition = || cards::CardDefinition {
            name: cards::CardName::from("Soldier"),
            cost: cards::Cost::default(),
            type_line: cards::TypeLine::default(),
            power_toughness: None,
            text: Vec::new(),
        };
        let token = TokenDefinition::from(soldier);
        assert_eq!(*token.definition().name, "Soldier");
        assert_eq!(token, TokenDefinition::from(soldier));
    }
}
