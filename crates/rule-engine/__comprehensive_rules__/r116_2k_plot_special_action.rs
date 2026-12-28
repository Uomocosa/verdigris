use bevy::prelude::Commands;
use bevy::prelude::MessageReader;
use bevy::prelude::MessageWriter;
use bevy::prelude::ParamSet;

use vocabulary::logic::event::Event;

use crate::Attempt;
use crate::Did;
use crate::EXILE;
use crate::actions;
use crate::datalog;
use crate::events;
use crate::rules;
use crate::stack;
use crate::zones;

/// 116.2k A player who has a card with plot in their hand may exile that card. This is a
/// special action. A player can take this action any time they have priority during their
/// own turn while the stack is empty. See rule 702.170, “Plot.”
///
/// # Notes
///
/// The timing here is 116.2k's and 702.170a's together: 702.170a says “during your main
/// phase”, which 116.2k does not repeat, so the intersection (own main phase, stack empty,
/// priority held) is enforced. The legality asked here (`Solver::plot_legality`) is the same
/// one the legal-action listing and the test oracle ask, so the three agree, as in
/// `r116_2b_turn_face_up`.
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
        let legality = {
            let rules = sets.p1();
            datalog::Solver::plot_legality(&rules, card, action.player)
        };
        if legality != rules::Legality::Legal {
            bevy::log::trace!(
                target: "verdigris::116.2k",
                ?card,
                player = ?action.player,
                ?legality,
                "702.170a: cannot plot"
            );
            rejected.write(actions::Rejected::CannotPlot { card });
            continue;
        }
        let ability = {
            let rules = sets.p1();
            rules
                .definitions
                .get(card)
                .ok()
                .and_then(|definition| definition.plot_abilities().into_iter().next())
        };
        let Some(ability) = ability else {
            rejected.write(actions::Rejected::CannotPlot { card });
            continue;
        };
        let paid = sets.p0().pay_total_cost(
            &mut commands,
            card,
            &stack::UnpaidCost {
                mana: ability.plot_cost,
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
                target: "verdigris::116.2k",
                ?card,
                player = ?action.player,
                "702.170a: the plot cost could not be paid"
            );
            rejected.write(actions::Rejected::CannotPlot { card });
            continue;
        }
        let Some(exile) = sets.p1().zones.find(EXILE, None) else {
            rejected.write(actions::Rejected::CannotPlot { card });
            continue;
        };
        let Some(from) = sets
            .p1()
            .entities
            .get(card)
            .ok()
            .and_then(|found| found.get::<zones::InZone>().copied())
        else {
            rejected.write(actions::Rejected::CannotPlot { card });
            continue;
        };
        plots.write(Did(events::Plot {
            card,
            player: action.player,
        }));
        sets.p0().announcer.zone_moves.write(Attempt(events::MoveToZone {
            exiled_by: None,
            object: card,
            to: exile,
            from: Some(*from),
            cause: events::Plot::ID,
            counters: Vec::new(),
            is_entering_tapped: false,
            enters_face: None,
            then: Some(Box::new(
                vocabulary::card_text::becomes(vocabulary::keywords::plot::PLOTTED).object_from(
                    vocabulary::terms::ArgRef::NewObjectIn {
                        object: events::MoveToZone::OBJECT,
                        zone: events::MoveToZone::TO,
                    },
                ),
            )),
        }));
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

    const PLOTTED: vocabulary::terms::Designation = vocabulary::keywords::plot::PLOTTED;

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
