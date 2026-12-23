use bevy::prelude::Entity;

use crate::cards;
use crate::datalog;
use crate::events;
use crate::players;
use crate::rules;
use crate::turns;
use crate::zones;

pub fn suspend_legality(
    answers: &rules::Rules,
    card: Entity,
    player: players::PlayerId,
) -> rules::Legality {
    let mut why: Vec<rules::Why> = Vec::new();
    let state = answers.state.single().ok();
    let holder = state.and_then(|state| state.priority.holder);
    if holder != Some(player) {
        why.push(rules::Why::Restriction(events::suspend::NO_PRIORITY));
    }
    let Ok(found) = answers.entities.get(card) else {
        return rules::Legality::Illegal(
            why.into_iter()
                .chain([rules::Why::Restriction(events::suspend::NOT_IN_HAND)])
                .collect(),
        );
    };
    let in_hand = found.get::<zones::InZone>().is_some_and(|in_zone| {
        answers.zones.find(zones::ZoneName::Hand, Some(player)) == Some(**in_zone)
    });
    if !in_hand {
        why.push(rules::Why::Restriction(events::suspend::NOT_IN_HAND));
    }
    let owned = found.get::<cards::Owner>().is_some_and(|owner| **owner == player);
    if !owned {
        why.push(rules::Why::Restriction(events::suspend::NOT_OWNED));
    }
    let cast_event = events::Cast {
        spell: card,
        caster: player,
    };
    let modifications = rules::ModificationsCache::new(answers);
    for change in datalog::Solver::holder_changes(
        answers,
        &modifications,
        &cast_event,
        rules::Target::event::<events::Cast>(),
    ) {
        if let rules::Change::Restrict { restriction, .. } = change
            && !answers.eval(&restriction.condition, &cast_event, Some(card))
        {
            why.push(rules::Why::Restriction(restriction.id));
        }
    }
    let definition = answers.definitions.get(card).ok();
    let Some(cost) = definition
        .and_then(|definition| definition.suspend_abilities().into_iter().next())
        .map(|ability| ability.suspend_cost)
    else {
        why.push(rules::Why::Restriction(events::suspend::NO_SUSPEND_ABILITY));
        return rules::Legality::Illegal(why);
    };
    let instant_speed = definition.is_some_and(|definition| {
        definition.type_line.types.contains(&vocabulary::terms::CardType::Instant)
            || definition.keywords().any(|keyword| keyword.id == vocabulary::keywords::flash().id)
    });
    if !instant_speed {
        let sorcery_timing = state.is_some_and(|state| {
            state.turn.active == player
                && matches!(
                    state.turn.step,
                    turns::Step::PrecombatMain | turns::Step::PostcombatMain
                )
        });
        let event = events::Suspend { card, player };
        if !sorcery_timing || !answers.eval(&rules::stack_empty(), &event, Some(card)) {
            why.push(rules::Why::Restriction(
                events::suspend::CANNOT_BEGIN_CASTING,
            ));
        }
    }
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
        why.push(rules::Why::Restriction(events::suspend::CANNOT_PAY));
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

    use super::suspend_legality;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([ANCESTRAL_VISION, FOREST]).mana_pool(mana![U]), P2]);
        let [vision] = game.player(p1).cards_in(HAND).exactly::<1>(ANCESTRAL_VISION)?;
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.app.update();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                suspend_legality(&answers.rules, *vision, p1.id),
                rules::Legality::Legal,
                "702.62a: priority in own main phase with empty stack, suspend cost in the pool"
            );
            assert_eq!(
                suspend_legality(&answers.rules, *forest, p1.id),
                rules::Legality::Illegal(vec![rules::Why::Restriction(
                    crate::events::suspend::NO_SUSPEND_ABILITY
                )]),
                "702.62a: a card with no suspend ability cannot be suspended"
            );
        })
        .unwrap();
        Ok(())
    }
}
