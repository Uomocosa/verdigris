use crate::logic;
use crate::terms;

/// One thing a plugin asks for with one card, in the plugin author's words:
/// `cards.add(..)`, `cards.replace(..)` or `cards.remove(..)`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CardRequest {
    Add(logic::CardDefinition),
    Replace(logic::CardDefinition),
    Remove(terms::CardName),
}
