use bevy::prelude::Entity;

use crate::datalog;
use crate::events;
use crate::players;
use crate::rules;

pub fn suspend_legality(
    answers: &rules::Rules,
    card: Entity,
    player: players::PlayerId,
) -> rules::Legality {
    let mut why: Vec<rules::Why> = Vec::new();
    let holder = answers.state.single().ok().and_then(|state| state.priority.holder);
    if holder != Some(player) {
        why.push(rules::Why::Restriction(events::suspend::NO_PRIORITY));
    }
    let event = events::Suspend { card, player };
    why.extend(datalog::Solver::special_action_whys(
        answers,
        card,
        player,
        &event,
        events::Suspend::CARD,
        &rules::SpecialActionRestrictions {
            not_own_turn: None,
            not_main_phase: None,
            stack_not_empty: None,
            not_in_hand: Some(events::suspend::NOT_IN_HAND),
            not_owned: Some(events::suspend::NOT_OWNED),
            no_ability: events::suspend::NO_SUSPEND_ABILITY,
            cannot_pay: events::suspend::CANNOT_PAY,
            designation: None,
            cannot_begin_casting: Some(events::suspend::CANNOT_BEGIN_CASTING),
        },
        magic_vocabulary::terms::KeywordId("702.62a/suspend"),
    ));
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
            let prohibition = rules::Why::Restriction(restriction.id);
            if !why.contains(&prohibition) {
                why.push(prohibition);
            }
        }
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
