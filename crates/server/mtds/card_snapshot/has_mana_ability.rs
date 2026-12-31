use verdigris_rule_engine::abilities;
use verdigris_rule_engine::cards::LandType;

use crate::CardSnapshot;

pub fn has_mana_ability(card: &CardSnapshot) -> bool {
    if let Some(current) = &card.current_characteristics {
        let land_type =
            current.subtypes.iter_known().any(|subtype| LandType::from_subtype(subtype).is_some());
        return land_type
            || current.activated_abilities.iter().any(|ability| {
                matches!(
                    ability,
                    abilities::ActivatedAbility::Mana { cost, .. } if cost.tap_and_maybe_sacrifice_this()
                )
            });
    }
    card.definition
        .as_ref()
        .is_some_and(verdigris_rule_engine::cards::CardDefinition::has_mana_ability)
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::{GRIZZLY_BEARS, THE_MIND_STONE};

    use bevy::prelude::Entity;

    use crate::{CardSnapshot, CardVisibility};

    use super::has_mana_ability;

    #[test]
    fn test_usage() {
        let stone = CardSnapshot::from_engine(
            Entity::PLACEHOLDER,
            Some((THE_MIND_STONE.definition)()),
            None,
            None,
            None,
            None,
            CardVisibility::Front,
            false,
            false,
        );
        assert!(has_mana_ability(&stone));
        let bears = CardSnapshot::from_engine(
            Entity::PLACEHOLDER,
            Some((GRIZZLY_BEARS.definition)()),
            None,
            None,
            None,
            None,
            CardVisibility::Front,
            false,
            false,
        );
        assert!(!has_mana_ability(&bears));
    }
}
