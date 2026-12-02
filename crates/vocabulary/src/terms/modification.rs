use crate::terms;

/// A change an ability makes to an object or to a rule.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Modification {
    Characteristic(terms::Layered),
    Rule(terms::RuleChange),
    Triggered(Box<terms::TriggeredAbility>),
}

#[rustfmt::skip]
impl From<terms::TriggeredAbility> for Modification {
    fn from(ability: terms::TriggeredAbility) -> Self { Self::Triggered(Box::new(ability)) }
}
