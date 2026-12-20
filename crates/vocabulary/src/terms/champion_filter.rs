use crate::logic;
use derive_more::Deref;

/// The filter that names what a permanent champions: “Champion an [object]” (702.72a).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct ChampionFilter(pub logic::Filter);
