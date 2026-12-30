use crate::logic;
use crate::terms;

/// A named rule that forbids an action when its condition holds.
pub type Restriction = terms::Statement<logic::RestrictionId>;
