use crate::cards;
use crate::terms::Keyword;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Layered {
    ModifyPT { power: i32, toughness: i32 },
    GainKeyword(Keyword),
    LoseKeyword(Keyword),
    BecomeColor(Vec<cards::Color>),
}
