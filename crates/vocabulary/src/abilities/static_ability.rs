use crate::abilities;
use crate::terms;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StaticAbility {
    Keyword(terms::Keyword),
    Continuous(Box<abilities::Continuous>),
    Replacement(abilities::Replacement),
}

impl From<terms::Keyword> for StaticAbility {
    fn from(keyword: terms::Keyword) -> Self {
        Self::Keyword(keyword)
    }
}

impl From<abilities::Continuous> for StaticAbility {
    fn from(ability: abilities::Continuous) -> Self {
        Self::Continuous(Box::new(ability))
    }
}

impl From<abilities::Replacement> for StaticAbility {
    fn from(replacement: abilities::Replacement) -> Self {
        Self::Replacement(replacement)
    }
}
