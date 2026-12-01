use crate::rules;
use crate::terms::Layered;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Modification {
    Characteristic(Layered),
    Rule(rules::RuleChange),
}
