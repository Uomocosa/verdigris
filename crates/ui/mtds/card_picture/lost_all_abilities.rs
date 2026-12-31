use verdigris_rule_engine::cards;

use crate::CardSnapshot;

pub fn lost_all_abilities(card: &CardSnapshot) -> bool {
    let Some(current) = &card.current_characteristics else {
        return false;
    };
    let current_empty = current.keywords.is_empty()
        && current.triggered_abilities.is_empty()
        && current.activated_abilities.is_empty()
        && current.continuous_abilities.is_empty()
        && current.any_time_abilities.is_empty()
        && current.state_based_abilities.is_empty()
        && current.turn_based_abilities.is_empty()
        && current.sector_choices.is_empty()
        && current.bandings.is_empty()
        && current.replacement_abilities.is_empty()
        && current.spell_ability.is_none();
    if !current_empty {
        return false;
    }
    let Some(definition) = &card.definition else {
        return false;
    };
    let printed = cards::Characteristics::from_printed(definition, true);
    !printed.keywords.is_empty()
        || !printed.triggered_abilities.is_empty()
        || !printed.activated_abilities.is_empty()
        || !printed.continuous_abilities.is_empty()
        || !printed.any_time_abilities.is_empty()
        || !printed.state_based_abilities.is_empty()
        || !printed.turn_based_abilities.is_empty()
        || !printed.sector_choices.is_empty()
        || !printed.bandings.is_empty()
        || !printed.replacement_abilities.is_empty()
        || printed.spell_ability.is_some()
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::testing::PreviewCard;

    use super::lost_all_abilities;

    #[test]
    fn test_usage() {
        let card = PreviewCard::new((GRIZZLY_BEARS.definition)()).build();
        assert!(!lost_all_abilities(&card));
    }
}
