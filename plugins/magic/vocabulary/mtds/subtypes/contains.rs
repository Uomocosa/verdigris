use crate::CREATURE_TYPES;
use crate::logic;
use crate::terms;

pub fn contains(subtypes: &logic::Subtypes, subtype: terms::SubtypeId) -> bool {
    subtypes.listed.contains(&subtype)
        || (subtypes.is_every_creature_type && CREATURE_TYPES.contains(&subtype))
}

#[cfg(test)]
mod tests {
    use crate::constants::{SLIVER, WALL};
    use crate::logic;

    use super::contains;

    #[test]
    fn test_usage() {
        let listed = logic::Subtypes::from(vec![SLIVER]);
        assert!(contains(&listed, SLIVER));
        assert!(!contains(&listed, WALL));

        let every = logic::Subtypes {
            listed: Vec::new(),
            is_every_creature_type: true,
        };
        assert!(contains(&every, WALL));
    }
}
