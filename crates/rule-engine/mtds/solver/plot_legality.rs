use bevy::prelude::Entity;

use crate::datalog;
use crate::events;
use crate::players;
use crate::rules;

pub fn plot_legality(
    answers: &rules::Rules,
    card: Entity,
    player: players::PlayerId,
) -> rules::Legality {
    let mut why: Vec<rules::Why> = Vec::new();
    let holder = answers.state.single().ok().and_then(|state| state.priority.holder);
    if holder != Some(player) {
        why.push(rules::Why::Restriction(events::plot::NO_PRIORITY));
    }
    let event = events::Plot { card, player };
    why.extend(datalog::Solver::special_action_whys(
        answers,
        card,
        player,
        &event,
        events::Plot::CARD,
        &rules::SpecialActionRestrictions {
            not_own_turn: Some(events::plot::NOT_OWN_TURN),
            not_main_phase: Some(events::plot::NOT_MAIN_PHASE),
            stack_not_empty: Some(events::plot::STACK_NOT_EMPTY),
            not_in_hand: Some(events::plot::NOT_IN_HAND),
            not_owned: Some(events::plot::NOT_OWNED),
            no_ability: events::plot::NO_PLOT_ABILITY,
            cannot_pay: events::plot::CANNOT_PAY,
            designation: None,
            cannot_begin_casting: None,
        },
        magic_vocabulary::terms::KeywordId("702.170a/plot"),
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
