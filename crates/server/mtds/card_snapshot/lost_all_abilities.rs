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
    use bevy::prelude::Entity;
    use verdigris_rule_engine::BATTLEFIELD;
    use verdigris_rule_engine::testing::{
        GRAVITY_SPHERE, GRIZZLY_BEARS, MockGame, P1, P2, WIND_DRAKE,
    };

    use crate::{CardSnapshot, CardVisibility};

    use super::lost_all_abilities;

    #[test]
    fn test_usage() {
        let card = CardSnapshot::from_engine(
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
        assert!(!lost_all_abilities(&card));

        let (mut game, [p1, _p2]) =
            MockGame::new([P1.battlefield([WIND_DRAKE, GRAVITY_SPHERE]), P2]);
        let [_drake] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE).expect("drake");
        game.play([p1.pass_priority()]).expect("static applies");
        let drake = CardSnapshot::from_zone(&mut game, p1, BATTLEFIELD, p1)
            .into_iter()
            .find(|card| card.name() == "Wind Drake")
            .expect("snapshot on the battlefield");
        assert!(lost_all_abilities(&drake), "flying was its only ability");
    }
}
