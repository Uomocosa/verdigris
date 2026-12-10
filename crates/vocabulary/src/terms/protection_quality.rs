use crate::logic;
use derive_more::Deref;

/// The [quality] a protection ability names (702.16a).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct ProtectionQuality(pub logic::Filter);
