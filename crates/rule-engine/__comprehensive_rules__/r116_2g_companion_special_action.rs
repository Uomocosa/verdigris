use bevy::prelude::{Commands, MessageReader, MessageWriter, ParamSet};

use crate::Did;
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
/// The cost and effect are read from the keyword's written `special_action` by the generic
/// 116.2 runner (`Rules::special_action_move`), and its written `only_if` (own main phase,
/// empty stack, still the revealed companion) by the generic special-action legality;
/// this file keeps only the match on its action and the values it passes to
/// the shared runner (`CostPayment::run_special_action`
/// (`mtds/cost_payment/run_special_action.rs`)): its `Did` event, keyword id, legality, `Rejected`
/// and log lines. The legality asked here (`Solver::companion_legality`) is the same one the
/// legal-action listing and the test oracle ask, as in `r116_2h_foretell_special_action`. The card
/// is outside the game (400.11: outside the game is not a zone), so the move has no `from` zone;
/// the revealed-companion designation is dropped by the zone change, which is also what makes the
/// action once per game (702.139c: “Once you take the special action and put the card with
/// companion into your hand, it remains in the game until the game ends”).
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
        stack::CostPayment::run_special_action(
            &mut stack::SpecialActionRun {
                sets: &mut sets,
                commands: &mut commands,
                rejected: &mut rejected,
                did: &mut companions,
            },
            card,
            action.player,
            events::Companion {
                card,
                player: action.player,
            },
            magic_vocabulary::terms::KeywordId("702.139/companion"),
            datalog::Solver::companion_legality,
            |card| actions::Rejected::CannotCompanion { card },
            "702.139a: cannot take the companion special action",
            "702.139a: the {3} could not be paid",
        );
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;

    use crate::cards;
    use crate::mana;

    use crate::testing::*;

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
