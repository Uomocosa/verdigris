use bevy::prelude::Entity;

use crate::datalog;
use crate::events;
use crate::players;
use crate::rules;

pub fn foretell_legality(
    answers: &rules::Rules,
    card: Entity,
    player: players::PlayerId,
) -> rules::Legality {
    let mut why: Vec<rules::Why> = Vec::new();
    let holder = answers.state.single().ok().and_then(|state| state.priority.holder);
    if holder != Some(player) {
        why.push(rules::Why::Restriction(events::foretell::NO_PRIORITY));
    }
    let event = events::Foretell { card, player };
    why.extend(datalog::Solver::special_action_whys(
        answers,
        card,
        player,
        &event,
        events::Foretell::CARD,
        &rules::SpecialActionRestrictions {
            not_own_turn: Some(events::foretell::NOT_OWN_TURN),
            not_main_phase: None,
            stack_not_empty: None,
            not_in_hand: Some(events::foretell::NOT_IN_HAND),
            not_owned: Some(events::foretell::NOT_OWNED),
            no_ability: events::foretell::NO_FORETELL_ABILITY,
            cannot_pay: events::foretell::CANNOT_PAY,
            designation: None,
            cannot_begin_casting: None,
        },
        magic_vocabulary::terms::KeywordId("702.143a/foretell"),
    ));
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
