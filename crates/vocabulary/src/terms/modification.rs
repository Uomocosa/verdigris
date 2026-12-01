use crate::terms;
use crate::terms::Layered;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Modification {
    Characteristic(Layered),
    Rule(terms::RuleChange),
}
