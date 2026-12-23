use bevy::prelude::Entity;

use crate::REVEALED_COMPANION;
use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::turns;

pub fn companion_legality(
    answers: &rules::Rules,
    card: Entity,
    player: players::PlayerId,
) -> rules::Legality {
    let mut why: Vec<rules::Why> = Vec::new();
    let state = answers.state.single().ok();
    let holder = state.and_then(|state| state.priority.holder);
    if holder != Some(player) {
        why.push(rules::Why::Restriction(events::companion::NO_PRIORITY));
    }
    if state.is_none_or(|state| state.turn.active != player) {
        why.push(rules::Why::Restriction(events::companion::NOT_OWN_TURN));
    }
    let in_main_phase = state.is_some_and(|state| {
        matches!(
            state.turn.step,
            turns::Step::PrecombatMain | turns::Step::PostcombatMain
        )
    });
    if !in_main_phase {
        why.push(rules::Why::Restriction(events::companion::NOT_MAIN_PHASE));
    }
    let event = events::Companion { card, player };
    if !answers.eval(&rules::stack_empty(), &event, Some(card)) {
        why.push(rules::Why::Restriction(events::companion::STACK_NOT_EMPTY));
    }
    let Ok(found) = answers.entities.get(card) else {
        return rules::Legality::Illegal(
            why.into_iter()
                .chain([
                    rules::Why::Restriction(events::companion::NOT_REVEALED_COMPANION),
                    rules::Why::Restriction(events::companion::NOT_OWNED),
                ])
                .collect(),
        );
    };
    let revealed =
        found.get::<cards::Designations>().is_some_and(|held| held.contains(REVEALED_COMPANION));
    if !revealed {
        why.push(rules::Why::Restriction(
            events::companion::NOT_REVEALED_COMPANION,
        ));
    }
    let owned = found.get::<cards::Owner>().is_some_and(|owner| **owner == player);
    if !owned {
        why.push(rules::Why::Restriction(events::companion::NOT_OWNED));
    }
    let has_companion_ability = answers
        .definitions
        .get(card)
        .is_ok_and(|definition| !definition.companion_abilities().is_empty());
    if !has_companion_ability {
        why.push(rules::Why::Restriction(
            events::companion::NO_COMPANION_ABILITY,
        ));
        return rules::Legality::Illegal(why);
    }
    let mut pool = answers
        .entities
        .get(*player)
        .ok()
        .and_then(|found| found.get::<cards::ManaPool>().copied())
        .unwrap_or_default();
    if !pool.pay(vocabulary::cost![3]) {
        why.push(rules::Why::Restriction(events::companion::CANNOT_PAY));
    }
    if why.is_empty() {
        rules::Legality::Legal
    } else {
        rules::Legality::Illegal(why)
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::mana;
    use crate::rules;
    use crate::testing::*;

    use super::companion_legality;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.companion(KAHEERA_THE_ORPHANGUARD).mana_pool(mana![3]),
            P2,
        ]);
        let companion: Entity =
            game.revealed_companion().expect("the revealed companion was spawned");
        game.app.update();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                companion_legality(&answers.rules, companion, p1.id),
                rules::Legality::Legal,
                "116.2g: priority in own main phase, empty stack, {{3}} in the pool"
            );
        })
        .unwrap();
    }
}
