use crate::logic;
use derive_more::Deref;

/// The lands whose presence lets a creature with landwalk go unblocked.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct LandwalkFilter(pub logic::Filter);
