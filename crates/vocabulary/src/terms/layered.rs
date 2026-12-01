use crate::logic;
use crate::terms;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Layered {
    ModifyPT { power: i32, toughness: i32 },
    GainKeyword(logic::Keyword),
    LoseKeyword(logic::Keyword),
    BecomeColor(Vec<terms::Color>),
}
