use crate::logic;
use crate::terms;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StaticAbility {
    Keyword(logic::Keyword),
    Continuous(Box<terms::Continuous>),
    Replacement(terms::Replacement),
}

impl From<logic::Keyword> for StaticAbility {
    fn from(keyword: logic::Keyword) -> Self {
        Self::Keyword(keyword)
    }
}

impl From<terms::Continuous> for StaticAbility {
    fn from(ability: terms::Continuous) -> Self {
        Self::Continuous(Box::new(ability))
    }
}

impl From<terms::Replacement> for StaticAbility {
    fn from(replacement: terms::Replacement) -> Self {
        Self::Replacement(replacement)
    }
}
