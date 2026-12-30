/// How a type-changing effect treats prior types and subtypes (205.1b).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum BecomeTypesRetention {
    /// All prior types, supertypes and subtypes are retained: "in addition to its other
    /// types" (702.161a living metal) and "becomes an artifact creature" (702.122a crew).
    RetainAll,
    /// All prior types and subtypes other than creature types are retained, and existing
    /// creature types are replaced: "becomes a [creature type] artifact creature"
    /// (702.113a awaken's Elemental).
    ReplaceCreatureSubtypes,
}
