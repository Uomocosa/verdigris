use bevy::prelude::Entity;

use crate::REVEALED_COMPANION;
use crate::datalog;
use crate::events;
use crate::players;
use crate::rules;

pub fn companion_legality(
    answers: &rules::Rules,
    card: Entity,
    player: players::PlayerId,
) -> rules::Legality {
    let mut why: Vec<rules::Why> = Vec::new();
    let holder = answers.state.single().ok().and_then(|state| state.priority.holder);
    if holder != Some(player) {
        why.push(rules::Why::Restriction(events::companion::NO_PRIORITY));
    }
    let event = events::Companion { card, player };
    why.extend(datalog::Solver::special_action_whys(
        answers,
        card,
        player,
        &event,
        events::Companion::CARD,
        &rules::SpecialActionRestrictions {
            not_own_turn: Some(events::companion::NOT_OWN_TURN),
            not_main_phase: Some(events::companion::NOT_MAIN_PHASE),
            stack_not_empty: Some(events::companion::STACK_NOT_EMPTY),
            not_in_hand: None,
            not_owned: Some(events::companion::NOT_OWNED),
            no_ability: events::companion::NO_COMPANION_ABILITY,
            cannot_pay: events::companion::CANNOT_PAY,
            designation: Some((
                REVEALED_COMPANION,
                events::companion::NOT_REVEALED_COMPANION,
            )),
            cannot_begin_casting: None,
        },
        magic_vocabulary::terms::KeywordId("702.139/companion"),
    ));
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
            P1.companion(KAHEERA_THE_ORPHANGUARD).empty_library().mana_pool(mana![3]),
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
