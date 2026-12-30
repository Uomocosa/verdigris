/// The mana cost of the spell being cast, named in “rather than pay [this object’s] mana
/// cost” (118.9). Built by `MANA_COST`, the argument of `Cost::rather_than`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct ManaCost;

/// “Rather than pay this spell’s mana cost” (118.9).
pub const MANA_COST: ManaCost = ManaCost;

#[cfg(test)]
mod tests {
    use super::{MANA_COST, ManaCost};

    #[test]
    fn test_usage() {
        assert_eq!(MANA_COST, ManaCost);
    }
}
