use crate::logic;
use derive_more::Deref;

/// The [quality] a protection ability names (702.16a).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct ProtectionQuality(pub logic::Filter);

impl ProtectionQuality {
    /// The [quality] a protection ability names (702.16a), from anything that reads as a filter.
    #[must_use]
    pub fn new(quality: impl Into<logic::Filter>) -> Self {
        Self(quality.into())
    }
}
