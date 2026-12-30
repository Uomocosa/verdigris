/// How an alternative cost says the spell is cast.
///
/// Carried on `terms::ActionCost::form` by the ability that grants the cost:
/// the keyword says its own casting form (disturb: cast transformed; more than
/// meets the eye: cast converted; prototype: cast prototyped), and
/// `CastForm::for_alternative_cost` reads it from there instead of comparing keyword
/// ids. Later ways to cast (bestow, mutate, face down) say their form the same way,
/// in this one carrier.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
pub enum CastFormKind {
    /// 118.9: an alternative cost that casts the card as printed.
    #[default]
    Alternative,
    /// 702.37a: cast face down.
    FaceDown,
    /// 702.103a: cast bestowed.
    Bestowed,
    /// 702.146a: cast transformed (712.8c: back face up).
    Transformed,
    /// 702.162a: cast converted (712.8c: back face up, 701.28).
    Converted,
    /// 702.140a: cast for its mutate cost.
    Mutating,
    /// 702.160a: cast prototyped.
    Prototype,
}

#[cfg(test)]
mod tests {
    use crate::terms::CastFormKind;

    #[test]
    fn test_usage() {
        assert_eq!(CastFormKind::default(), CastFormKind::Alternative);
        assert_ne!(CastFormKind::Transformed, CastFormKind::Converted);
        assert_eq!(CastFormKind::Transformed, CastFormKind::Transformed);
    }
}
