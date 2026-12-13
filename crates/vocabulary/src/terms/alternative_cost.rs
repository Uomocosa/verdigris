use crate::logic;
use crate::terms;

/// An alternative cost a spell may be cast for (CR 118.9), available from a specific zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AlternativeCost {
    pub id: terms::KeywordId,
    pub cost: logic::Cost,
    pub from: terms::ZoneName,
}
