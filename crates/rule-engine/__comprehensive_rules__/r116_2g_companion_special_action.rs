use bevy::prelude::{Commands, MessageReader, MessageWriter, ParamSet};

use vocabulary::logic::event::Event;

use crate::Attempt;
use crate::Did;
use crate::HAND;
use crate::actions;
use crate::datalog;
use crate::events;
use crate::rules;
use crate::stack;

/// 116.2g A player who has chosen a companion may pay {3} to put that card from outside the
/// game into their hand. This is a special action. A player can take this action any time they
/// have priority and the stack is empty during a main phase of their turn, but only if they
/// haven’t done so yet this game. (See rule 702.139, “Companion.”)
///
/// # Notes
///
/// The legality asked here (`Solver::companion_legality`) is the same one the legal-action
/// listing and the test oracle ask, as in `r116_2h_foretell_special_action`. The card is
/// outside the game (400.11: outside the game is not a zone), so the move has no `from` zone;
/// the revealed-companion designation is dropped by the zone change, which is also what makes
/// the action once per game (702.139c: “Once you take the special action and put the card
/// with companion into your hand, it remains in the game until the game ends”).
pub fn r116_2g_companion_special_action(
    mut actions: MessageReader<actions::PlayerAction>,
    mut rejected: MessageWriter<actions::Rejected>,
    mut companions: MessageWriter<Did<events::Companion>>,
    mut commands: Commands,
    mut sets: ParamSet<(stack::CostPayment<'_, '_>, rules::Rules<'_, '_>)>,
) {
    for action in actions.read() {
        let actions::Action::Companion(card) = &action.action else {
            continue;
        };
        let card = *card;
        let legality = {
            let rules = sets.p1();
            datalog::Solver::companion_legality(&rules, card, action.player)
        };
        if legality != rules::Legality::Legal {
            bevy::log::trace!(
                target: "verdigris::116.2g",
                ?card,
                player = ?action.player,
                ?legality,
                "702.139a: cannot take the companion special action"
            );
            rejected.write(actions::Rejected::CannotCompanion { card });
            continue;
        }
        let paid = sets.p0().pay_total_cost(
            &mut commands,
            card,
            &stack::UnpaidCost {
                mana: vocabulary::cost![3],
                permanent: None,
                self_cost: None,
                tap_others: None,
                exile_materials: None,
            },
            action.player,
            None,
            None,
            None,
            None,
            None,
        );
        if !paid {
            bevy::log::trace!(
                target: "verdigris::116.2g",
                ?card,
                player = ?action.player,
                "702.139a: the {{3}} could not be paid"
            );
            rejected.write(actions::Rejected::CannotCompanion { card });
            continue;
        }
        let Some(hand) = sets.p1().zones.find(HAND, Some(action.player)) else {
            rejected.write(actions::Rejected::CannotCompanion { card });
            continue;
        };
        companions.write(Did(events::Companion {
            card,
            player: action.player,
        }));
        sets.p0().announcer.zone_moves.write(Attempt(events::MoveToZone {
            exiled_by: None,
            object: card,
            to: hand,
            from: None,
            cause: events::Companion::ID,
            counters: Vec::new(),
            is_entering_tapped: false,
            enters_face: None,
            then: None,
        }));
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::actions;
    use crate::cards;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;

    #[test]
    fn paying_three_puts_the_revealed_companion_into_hand() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.companion(KAHEERA_THE_ORPHANGUARD).mana_pool(mana![3]),
            P2,
        ]);
        let companion = game.revealed_companion().expect("the revealed companion was spawned");
        let companion = TestCard(companion);

        game.app.update();
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert!(
            legal.actions.contains(&(
                actions::Action::Companion(*companion),
                rules::Legality::Legal
            )),
            "116.2g: pay {{3}} in own main phase with priority and an empty stack, got {:?}",
            legal.actions
        );
        game.assert_legal_actions_agree()?;

        let rejections_before = game.rejection_count();
        game.play([p1.companion(companion)])?;

        assert!(
            game.player(p1).cards_in(HAND).has(KAHEERA_THE_ORPHANGUARD),
            "702.139a: put that card into your hand"
        );
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "702.139a: pay {{3}}"
        );
        assert_eq!(
            game.stack().count(),
            0,
            "116.2g: a special action doesn’t use the stack"
        );
        assert_eq!(
            game.priority_player(),
            Some(p1.id),
            "116.3: that player receives priority afterward"
        );
        assert_eq!(
            game.rejection_count(),
            rejections_before,
            "116.2g: accepted"
        );
        let _ = p2;
        Ok(())
    }

    #[test]
    fn kaheera_cast_paying_white_white_for_its_hybrid_symbols() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([KAHEERA_THE_ORPHANGUARD]).mana_pool(mana![1, W, W]),
            P2,
        ]);
        let [kaheera] = game.player(p1).cards_in(HAND).exactly::<1>(KAHEERA_THE_ORPHANGUARD)?;
        let definition = game.get::<cards::CardDefinition>(kaheera).unwrap();
        assert_eq!(
            definition.colors(),
            vec![cards::Color::White, cards::Color::Green],
            "202.2d: a hybrid mana symbol is all of its component colors"
        );
        assert_eq!(
            definition.cost.mana_value(),
            3,
            "202.3f: use the largest component of each hybrid symbol"
        );
        game.play([p1.cast(kaheera).pass_priority(), p2.pass_priority()])?;
        assert!(
            game.player(p1).cards_in(BATTLEFIELD).has(KAHEERA_THE_ORPHANGUARD),
            "107.4e: {{G/W}} can be paid with either white or green mana"
        );
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "{{1}}{{W}}{{W}} paid"
        );
        Ok(())
    }

    #[test]
    fn kaheera_cast_paying_green_green_for_its_hybrid_symbols() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([KAHEERA_THE_ORPHANGUARD]).mana_pool(mana![1, G, G]),
            P2,
        ]);
        let [kaheera] = game.player(p1).cards_in(HAND).exactly::<1>(KAHEERA_THE_ORPHANGUARD)?;
        game.play([p1.cast(kaheera).pass_priority(), p2.pass_priority()])?;
        assert!(
            game.player(p1).cards_in(BATTLEFIELD).has(KAHEERA_THE_ORPHANGUARD),
            "107.4e: {{G/W}} can be paid with either white or green mana"
        );
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "{{1}}{{G}}{{G}} paid"
        );
        Ok(())
    }
}
