use bevy::prelude::Entity;

use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::zones;

pub fn foretell_legality(
    answers: &rules::Rules,
    card: Entity,
    player: players::PlayerId,
) -> rules::Legality {
    let mut why: Vec<rules::Why> = Vec::new();
    let state = answers.state.single().ok();
    let holder = state.and_then(|state| state.priority.holder);
    if holder != Some(player) {
        why.push(rules::Why::Restriction(events::foretell::NO_PRIORITY));
    }
    if state.is_none_or(|state| state.turn.active != player) {
        why.push(rules::Why::Restriction(events::foretell::NOT_OWN_TURN));
    }
    let Ok(found) = answers.entities.get(card) else {
        return rules::Legality::Illegal(
            why.into_iter()
                .chain([rules::Why::Restriction(events::foretell::NOT_IN_HAND)])
                .collect(),
        );
    };
    let in_hand = found.get::<zones::InZone>().is_some_and(|in_zone| {
        answers.zones.find(zones::ZoneName::Hand, Some(player)) == Some(**in_zone)
    });
    if !in_hand {
        why.push(rules::Why::Restriction(events::foretell::NOT_IN_HAND));
    }
    let owned = found.get::<cards::Owner>().is_some_and(|owner| **owner == player);
    if !owned {
        why.push(rules::Why::Restriction(events::foretell::NOT_OWNED));
    }
    let has_foretell_ability = answers
        .definitions
        .get(card)
        .is_ok_and(|definition| !definition.foretell_abilities().is_empty());
    if !has_foretell_ability {
        why.push(rules::Why::Restriction(
            events::foretell::NO_FORETELL_ABILITY,
        ));
        return rules::Legality::Illegal(why);
    }
    let mut pool = answers
        .entities
        .get(*player)
        .ok()
        .and_then(|found| found.get::<cards::ManaPool>().copied())
        .unwrap_or_default();
    if !pool.pay(vocabulary::cost![2]) {
        why.push(rules::Why::Restriction(events::foretell::CANNOT_PAY));
    }
    if why.is_empty() {
        rules::Legality::Legal
    } else {
        rules::Legality::Illegal(why)
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;

    use super::foretell_legality;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([SAW_IT_COMING, FOREST]).mana_pool(mana![2]), P2]);
        let [saw] = game.player(p1).cards_in(HAND).exactly::<1>(SAW_IT_COMING)?;
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.app.update();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                foretell_legality(&answers.rules, *saw, p1.id),
                rules::Legality::Legal,
                "702.143a: priority on own turn with {{2}} in the pool"
            );
            assert_eq!(
                foretell_legality(&answers.rules, *forest, p1.id),
                rules::Legality::Illegal(vec![rules::Why::Restriction(
                    crate::events::foretell::NO_FORETELL_ABILITY
                )]),
                "702.143a: a card with no foretell ability cannot be foretold"
            );
        })
        .unwrap();
        Ok(())
    }
}
