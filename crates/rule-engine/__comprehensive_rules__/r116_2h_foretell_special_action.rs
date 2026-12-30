use bevy::prelude::Commands;
use bevy::prelude::MessageReader;
use bevy::prelude::MessageWriter;
use bevy::prelude::ParamSet;

use crate::Did;
use crate::actions;
use crate::datalog;
use crate::events;
use crate::rules;
use crate::stack;

/// 116.2h A player who has a card with foretell in their hand may pay {2} and exile that card
/// face down. This is a special action. A player may take this action any time they have
/// priority during their turn. See rule 702.143, “Foretell.”
///
/// # Notes
///
/// The cost and effect are read from the keyword's written `special_action` by the generic
/// 116.2 runner (`Rules::special_action_move`), and its written `functions_in`/`only_if`
/// (in hand, own turn) by the generic special-action legality; this file keeps only the match
/// on its action and the values it passes to the shared runner
/// (`CostPayment::run_special_action` (`mtds/cost_payment/run_special_action.rs`)): its `Did`
/// event, keyword id, legality, `Rejected` and log lines. The legality asked here
/// (`Solver::foretell_legality`) is the same one the legal-action listing and the test oracle ask,
/// so the three agree, as in `r116_2b_turn_face_up` and `r116_2k_plot_special_action`. Unlike plot,
/// there is no main-phase or empty-stack condition: 116.2h says “any time they have priority during
/// their turn” (702.143a), so foretelling is allowed in response to spells and abilities (Scryfall
/// ruling 2021-02-05). The exiled card is face down (406.3); that status is the `FORETOLD`
/// designation on the new object (see the keyword file’s `# Notes` for why it is not the
/// battlefield `FaceDown` status).
pub fn r116_2h_foretell_special_action(
    mut actions: MessageReader<actions::PlayerAction>,
    mut rejected: MessageWriter<actions::Rejected>,
    mut foretells: MessageWriter<Did<events::Foretell>>,
    mut commands: Commands,
    mut sets: ParamSet<(stack::CostPayment<'_, '_>, rules::Rules<'_, '_>)>,
) {
    for action in actions.read() {
        let actions::Action::Foretell(card) = &action.action else {
            continue;
        };
        let card = *card;
        stack::CostPayment::run_special_action(
            &mut stack::SpecialActionRun {
                sets: &mut sets,
                commands: &mut commands,
                rejected: &mut rejected,
                did: &mut foretells,
            },
            card,
            action.player,
            events::Foretell {
                card,
                player: action.player,
            },
            magic_vocabulary::terms::KeywordId("702.143a/foretell"),
            datalog::Solver::foretell_legality,
            |card| actions::Rejected::CannotForetell { card },
            "702.143a: cannot foretell",
            "702.143a: the {2} could not be paid",
        );
    }
}

#[cfg(test)]
mod tests {
    use crate::EXILE;
    use crate::HAND;
    use crate::actions;
    use crate::cards;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;

    const FORETOLD: magic_vocabulary::terms::Designation =
        magic_vocabulary::keywords::foretell::FORETOLD;
    const FACE_DOWN: magic_vocabulary::terms::Designation = magic_vocabulary::FACE_DOWN;

    #[test]
    fn foretelling_exiles_the_card_face_down_and_pays_two() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([SAW_IT_COMING]).mana_pool(mana![2]), P2]);
        let [saw] = game.player(p1).cards_in(HAND).exactly::<1>(SAW_IT_COMING)?;

        game.app.update();
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert!(
            legal.actions.contains(&(actions::Action::Foretell(*saw), rules::Legality::Legal)),
            "702.143a: pay {{2}} during your turn with priority, got {:?}",
            legal.actions
        );
        game.assert_legal_actions_agree()?;
        let [saw] = game.player(p1).cards_in(HAND).exactly::<1>(SAW_IT_COMING)?;

        let rejections_before = game.rejection_count();
        game.play([p1.foretell(saw)])?;

        let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(SAW_IT_COMING)?;
        assert!(
            game.get::<cards::Designations>(*exiled).is_some_and(|held| held.contains(FORETOLD)),
            "702.143a: exiled face down as a foretold card (406.3)"
        );
        assert!(
            game.get::<cards::Designations>(*exiled).is_some_and(|held| held.contains(FACE_DOWN)),
            "406.3: the exiled card carries the general face-down mark"
        );
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "702.143a: pay {{2}} \u{2014} not the foretell cost and not the mana cost"
        );
        assert_eq!(
            game.stack().count(),
            0,
            "116.2h: a special action doesn’t use the stack"
        );
        assert_eq!(
            game.priority_player(),
            Some(p1.id),
            "116.3: that player receives priority afterward"
        );
        assert_eq!(
            game.rejection_count(),
            rejections_before,
            "702.143a: foretelling was accepted"
        );
        Ok(())
    }
}
