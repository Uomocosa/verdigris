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

/// 116.2k A player who has a card with plot in their hand may exile that card. This is a
/// special action. A player can take this action any time they have priority during their
/// own turn while the stack is empty. See rule 702.170, “Plot.”
///
/// # Notes
///
/// The cost and effect are read from the keyword's written `special_action` by the generic
/// 116.2 runner (`Rules::special_action_move`), and its written `functions_in`/`only_if`
/// by the generic special-action legality; this file keeps only the match on its action and the
/// values it passes to the shared runner (`CostPayment::run_special_action`
/// (`mtds/cost_payment/run_special_action.rs`)): its `Did` event, keyword id, legality, `Rejected`
/// and log lines. The timing here is 116.2k's and 702.170a's together: 702.170a
/// says “during your main phase”, which 116.2k does not repeat, so the intersection (own main
/// phase, stack empty, priority held) is enforced. The legality asked here
/// (`Solver::plot_legality`) is the same one the legal-action listing and the test oracle ask, so
/// the three agree, as in `r116_2b_turn_face_up`.
pub fn r116_2k_plot_special_action(
    mut actions: MessageReader<actions::PlayerAction>,
    mut rejected: MessageWriter<actions::Rejected>,
    mut plots: MessageWriter<Did<events::Plot>>,
    mut commands: Commands,
    mut sets: ParamSet<(stack::CostPayment<'_, '_>, rules::Rules<'_, '_>)>,
) {
    for action in actions.read() {
        let actions::Action::Plot(card) = &action.action else {
            continue;
        };
        let card = *card;
        stack::CostPayment::run_special_action(
            &mut stack::SpecialActionRun {
                sets: &mut sets,
                commands: &mut commands,
                rejected: &mut rejected,
                did: &mut plots,
            },
            card,
            action.player,
            events::Plot {
                card,
                player: action.player,
            },
            magic_vocabulary::terms::KeywordId("702.170a/plot"),
            datalog::Solver::plot_legality,
            |card| actions::Rejected::CannotPlot { card },
            "702.170a: cannot plot",
            "702.170a: the plot cost could not be paid",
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

    const PLOTTED: magic_vocabulary::terms::Designation = magic_vocabulary::keywords::plot::PLOTTED;

    #[test]
    fn plotting_exiles_the_card_face_up_and_pays_the_plot_cost() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([DJINN_OF_FOOLS_FALL]).mana_pool(mana![3, U]), P2]);
        let [djinn] = game.player(p1).cards_in(HAND).exactly::<1>(DJINN_OF_FOOLS_FALL)?;

        game.app.update();
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert!(
            legal.actions.contains(&(actions::Action::Plot(*djinn), rules::Legality::Legal)),
            "702.170a: plot during own main phase with empty stack and the plot cost, got {:?}",
            legal.actions
        );
        game.assert_legal_actions_agree()?;

        let rejections_before = game.rejection_count();
        game.play([p1.plot(djinn)])?;

        let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(DJINN_OF_FOOLS_FALL)?;
        assert!(
            !game.has::<cards::FaceDown>(*exiled),
            "702.170a: plot exiles face up"
        );
        assert!(
            game.get::<cards::Designations>(*exiled).is_some_and(|held| held.contains(PLOTTED)),
            "702.170a: it becomes a plotted card"
        );
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "702.170a: pay [cost] \u{2014} the double-bracket plot cost, not the mana cost"
        );
        assert_eq!(
            game.stack().count(),
            0,
            "116.2k: a special action doesn’t use the stack"
        );
        assert_eq!(
            game.priority_player(),
            Some(p1.id),
            "116.3: that player receives priority afterward"
        );
        assert_eq!(
            game.rejection_count(),
            rejections_before,
            "702.170a: plotting was accepted"
        );
        Ok(())
    }
}
