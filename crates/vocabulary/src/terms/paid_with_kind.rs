/// Which characteristic of the object paid with a cost a reduction reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum PaidWithKind {
    /// The tapped creature’s power (702.180a).
    Power,
    /// The sacrificed permanent’s mana value (702.119a, 202.3).
    ManaValue,
    /// The sacrificed permanent’s mana cost (702.48a).
    ManaCost,
}
