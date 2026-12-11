use crate::logic;
use bevy::prelude::Component;
use derive_more::Deref;

/// 613.1d: the subtypes an object currently has after continuous effects.
#[derive(Component, Debug, Clone, PartialEq, Eq, Deref)]
pub struct EffectiveSubtypes(logic::Subtypes);

impl From<logic::Subtypes> for EffectiveSubtypes {
    fn from(subtypes: logic::Subtypes) -> Self {
        Self(subtypes)
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;

    use super::EffectiveSubtypes;

    #[test]
    fn test_usage() {
        let effective = EffectiveSubtypes::from(logic::Subtypes::from(Vec::new()));
        assert_eq!(effective.listed, Vec::new());
        assert!(!effective.is_every_creature_type);
    }
}
