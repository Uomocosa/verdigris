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
    card.definition.has_mana_ability()
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::{GRIZZLY_BEARS, THE_MIND_STONE};

    use crate::testing::PreviewCard;

    use super::has_mana_ability;

    #[test]
    fn test_usage() {
        let stone = PreviewCard::new((THE_MIND_STONE.definition)()).build();
        assert!(has_mana_ability(&stone));
        let bears = PreviewCard::new((GRIZZLY_BEARS.definition)()).build();
        assert!(!has_mana_ability(&bears));
    }
}
