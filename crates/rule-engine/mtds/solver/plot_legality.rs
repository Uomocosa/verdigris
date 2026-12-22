use bevy::prelude::Entity;

use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::turns;
use crate::zones;

pub fn plot_legality(
    answers: &rules::Rules,
    card: Entity,
    player: players::PlayerId,
) -> rules::Legality {
    let mut why: Vec<rules::Why> = Vec::new();
    let state = answers.state.single().ok();
    let holder = state.and_then(|state| state.priority.holder);
    if holder != Some(player) {
        why.push(rules::Why::Restriction(events::plot::NO_PRIORITY));
    }
    if state.is_none_or(|state| state.turn.active != player) {
        why.push(rules::Why::Restriction(events::plot::NOT_OWN_TURN));
    }
    let in_main_phase = state.is_some_and(|state| {
        matches!(
            state.turn.step,
            turns::Step::PrecombatMain | turns::Step::PostcombatMain
        )
    });
    if !in_main_phase {
        why.push(rules::Why::Restriction(events::plot::NOT_MAIN_PHASE));
    }
    let event = events::Plot { card, player };
    if !answers.eval(&rules::stack_empty(), &event, Some(card)) {
        why.push(rules::Why::Restriction(events::plot::STACK_NOT_EMPTY));
    }
    let Ok(found) = answers.entities.get(card) else {
        return rules::Legality::Illegal(
            why.into_iter().chain([rules::Why::Restriction(events::plot::NOT_IN_HAND)]).collect(),
        );
    };
    let in_hand = found.get::<zones::InZone>().is_some_and(|in_zone| {
        answers.zones.find(zones::ZoneName::Hand, Some(player)) == Some(**in_zone)
    });
    if !in_hand {
        why.push(rules::Why::Restriction(events::plot::NOT_IN_HAND));
    }
    let owned = found.get::<cards::Owner>().is_some_and(|owner| **owner == player);
    if !owned {
        why.push(rules::Why::Restriction(events::plot::NOT_OWNED));
    }
    let cost = answers
        .definitions
        .get(card)
        .ok()
        .and_then(|definition| definition.plot_abilities().into_iter().next())
        .map(|ability| ability.plot_cost);
    let Some(cost) = cost else {
        why.push(rules::Why::Restriction(events::plot::NO_PLOT_ABILITY));
        return rules::Legality::Illegal(why);
    };
    if cost.variable > 0 {
        why.push(rules::Why::NotPerformable);
        return rules::Legality::Illegal(why);
    }
    let mut pool = answers
        .entities
        .get(*player)
        .ok()
        .and_then(|found| found.get::<cards::ManaPool>().copied())
        .unwrap_or_default();
    if !pool.pay(cost) {
        why.push(rules::Why::Restriction(events::plot::CANNOT_PAY));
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

    use super::plot_legality;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.hand([DJINN_OF_FOOLS_FALL, FOREST]).mana_pool(mana![3, U]),
            P2,
        ]);
        let [djinn] = game.player(p1).cards_in(HAND).exactly::<1>(DJINN_OF_FOOLS_FALL)?;
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.app.update();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                plot_legality(&answers.rules, *djinn, p1.id),
                rules::Legality::Legal,
                "702.170a: priority in own main phase, empty stack, plot cost in the pool"
            );
            assert_eq!(
                plot_legality(&answers.rules, *forest, p1.id),
                rules::Legality::Illegal(vec![rules::Why::Restriction(
                    crate::events::plot::NO_PLOT_ABILITY
                )]),
                "702.170a: a card with no plot ability cannot be plotted"
            );
        })
        .unwrap();
        Ok(())
    }
}
