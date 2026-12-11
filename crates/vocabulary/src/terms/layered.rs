use crate::logic;
use crate::terms;

/// A change to an object's characteristics applied in a layer.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Layered {
    ModifyPT {
        power: i32,
        toughness: i32,
    },
    GainKeyword(logic::Keyword),
    LoseKeyword(logic::Keyword),
    BecomeColor(Vec<terms::Color>),
    /// 613.1d, 205.3m: the object is every creature type (702.73a).
    BecomeEveryCreatureType,
}
