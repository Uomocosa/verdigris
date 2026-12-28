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

/// 116.2f A player who has a card with suspend in their hand may exile that card. This is
/// a special action. A player can take this action any time they have priority, but only
/// if they could begin to cast that card by putting it onto the stack. See rule 702.62,
/// “Suspend.”
///
/// # Notes
///
/// The legality asked here (`Solver::suspend_legality`) is the same one the legal-action
/// listing and the test oracle ask, so the three agree, as in `r116_2b_turn_face_up` and
/// `r116_2k_plot_special_action`. The exile move carries the time counters (702.62a
/// “exile it with N time counters on it”); `r400_6_move_to_zone` puts a move’s counters
/// on the new object in any zone. “Could begin to cast” (702.62a, 702.62c) is judged as
/// cast timing only: targets and total cost are later steps of casting (601.2c–h) and do
/// not prevent suspending (Scryfall ruling 2024-02-02).
///
/// 702.62c “take into consideration any effects that would prohibit that card from being cast”
/// is read here too: each cast restriction from a static ability that the cast of this card
/// violates (`suspend_legality`, `holder_changes` for `Cast`) makes the suspend illegal, so
/// Rule of Law stops it. Restrictions that only the cast’s own timing or zone causes are not
/// counted: suspend checks those itself.
pub fn r116_2f_suspend_special_action(
    mut actions: MessageReader<actions::PlayerAction>,
    mut rejected: MessageWriter<actions::Rejected>,
    mut suspends: MessageWriter<Did<events::Suspend>>,
    mut commands: Commands,
    mut sets: ParamSet<(stack::CostPayment<'_, '_>, rules::Rules<'_, '_>)>,
) {
    for action in actions.read() {
        let actions::Action::Suspend(card) = &action.action else {
            continue;
        };
        let card = *card;
        let legality = {
            let rules = sets.p1();
            datalog::Solver::suspend_legality(&rules, card, action.player)
        };
        if legality != rules::Legality::Legal {
            bevy::log::trace!(
                target: "verdigris::116.2f",
                ?card,
                player = ?action.player,
                ?legality,
                "702.62a: cannot suspend"
            );
            rejected.write(actions::Rejected::CannotSuspend { card });
            continue;
        }
        let ability = {
            let rules = sets.p1();
            rules
                .definitions
                .get(card)
                .ok()
                .and_then(|definition| definition.suspend_abilities().into_iter().next())
        };
        let Some(ability) = ability else {
            rejected.write(actions::Rejected::CannotSuspend { card });
            continue;
        };
        let paid = sets.p0().pay_total_cost(
            &mut commands,
            card,
            &stack::UnpaidCost {
                mana: ability.suspend_cost,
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
                target: "verdigris::116.2f",
                ?card,
                player = ?action.player,
                "702.62a: the suspend cost could not be paid"
            );
            rejected.write(actions::Rejected::CannotSuspend { card });
            continue;
        }
        let Some(exile) = sets.p1().zones.find(EXILE, None) else {
            rejected.write(actions::Rejected::CannotSuspend { card });
            continue;
        };
        let Some(from) = sets
            .p1()
            .entities
            .get(card)
            .ok()
            .and_then(|found| found.get::<zones::InZone>().copied())
        else {
            rejected.write(actions::Rejected::CannotSuspend { card });
            continue;
        };
        suspends.write(Did(events::Suspend {
            card,
            player: action.player,
        }));
        sets.p0().announcer.zone_moves.write(Attempt(events::MoveToZone {
            exiled_by: None,
            object: card,
            to: exile,
            from: Some(*from),
            cause: events::Suspend::ID,
            counters: vec![vocabulary::terms::CounterAmount {
                count: vocabulary::terms::Amount::Fixed(
                    u32::try_from(ability.amount.0).unwrap_or(0),
                ),
                kind: vocabulary::TIME,
            }],
            is_entering_tapped: false,
            enters_face: None,
            then: None,
        }));
    }
}

#[cfg(test)]
mod tests {
    use crate::EXILE;
    use crate::HAND;
    use crate::actions;
    use crate::cards;
    use crate::counters;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn suspending_exiles_the_card_with_time_counters_and_pays_the_suspend_cost() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([ANCESTRAL_VISION]).mana_pool(mana![U]), P2]);
        let [vision] = game.player(p1).cards_in(HAND).exactly::<1>(ANCESTRAL_VISION)?;

        game.app.update();
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert!(
            legal.actions.contains(&(actions::Action::Suspend(*vision), rules::Legality::Legal)),
            "702.62a: pay {{U}} and exile with four time counters, got {:?}",
            legal.actions
        );
        game.assert_legal_actions_agree()?;

        let rejections_before = game.rejection_count();
        game.play([p1.suspend(vision)])?;

        let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(ANCESTRAL_VISION)?;
        assert_eq!(
            game.get::<counters::Counters>(*exiled).map(|held| held.get(vocabulary::TIME)),
            Some(4),
            "702.62a: exiled with four time counters on it"
        );
        assert!(
            !game.has::<cards::FaceDown>(*exiled),
            "702.62a: suspended cards are exiled face up (Scryfall ruling 2024-02-02)"
        );
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "702.62a: pay [cost] \u{2014} the suspend cost, not the mana cost"
        );
        assert_eq!(
            game.stack().count(),
            0,
            "116.2f: a special action doesn’t use the stack"
        );
        assert_eq!(
            game.priority_player(),
            Some(p1.id),
            "116.3: that player receives priority afterward"
        );
        assert_eq!(
            game.rejection_count(),
            rejections_before,
            "702.62a: suspending was accepted"
        );
        Ok(())
    }

    #[test]
    fn a_card_prohibited_from_beginning_to_cast_cannot_be_suspended() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([RULE_OF_LAW])
                .hand([ANCESTRAL_VISION, GRIZZLY_BEARS])
                .mana_pool(mana![1, G, U]),
            P2,
        ]);
        let [vision] = game.player(p1).cards_in(HAND).exactly::<1>(ANCESTRAL_VISION)?;
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bears).pass_priority(), p2.pass_priority()])?;

        game.act(p1, actions::Action::Suspend(*vision))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotSuspend { card: *vision }),
            "702.62c: Rule of Law prohibits beginning to cast a second spell this turn"
        );
        assert!(game.card(vision).is_in(HAND).of(p1), "still in hand");
        Ok(())
    }

    #[test]
    fn suspending_without_the_suspend_cost_is_not_listed_as_legal_and_is_refused() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([ANCESTRAL_VISION]).mana_pool(mana![R]), P2]);
        let [vision] = game.player(p1).cards_in(HAND).exactly::<1>(ANCESTRAL_VISION)?;

        game.app.update();
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert!(
            legal.actions.contains(&(
                actions::Action::Suspend(*vision),
                rules::Legality::Illegal(vec![rules::Why::Restriction(
                    events::suspend::CANNOT_PAY
                )]),
            )),
            "702.62a: pay [cost] \u{2014} without it is not listed as legal, got {:?}",
            legal.actions
        );
        game.assert_legal_actions_agree()?;

        game.act(p1, actions::Action::Suspend(*vision))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotSuspend { card: *vision }),
            "702.62a: refused without the suspend cost"
        );
        assert!(game.card(vision).is_in(HAND).of(p1), "still in hand");
        assert_eq!(game.mana_pool(p1), mana![R], "nothing was paid");
        Ok(())
    }

    #[test]
    fn a_sorcery_speed_card_cannot_be_suspended_during_combat() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::builder()
            .turn(1, turns::Step::DeclareAttackers)
            .players([P1.hand([ANCESTRAL_VISION]).mana_pool(mana![U]), P2]);
        let [vision] = game.player(p1).cards_in(HAND).exactly::<1>(ANCESTRAL_VISION)?;

        game.act(p1, actions::Action::Suspend(*vision))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotSuspend { card: *vision }),
            "116.2f: only if they could begin to cast that card"
        );
        assert!(game.card(vision).is_in(HAND).of(p1), "still in hand");
        assert_eq!(game.mana_pool(p1), mana![U], "nothing was paid");
        Ok(())
    }

    #[test]
    fn a_sorcery_speed_card_cannot_be_suspended_on_an_opponents_turn() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder()
            .turn(2, turns::Step::PrecombatMain)
            .players([P1.hand([ANCESTRAL_VISION]).mana_pool(mana![U]), P2.active()]);
        let [vision] = game.player(p1).cards_in(HAND).exactly::<1>(ANCESTRAL_VISION)?;

        game.play([p2.pass_priority()])?;
        assert_eq!(game.priority_player(), Some(p1.id));
        game.act(p1, actions::Action::Suspend(*vision))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotSuspend { card: *vision }),
            "116.2f/702.62a: a sorcery could not begin to be cast on an opponent’s turn"
        );
        assert!(game.card(vision).is_in(HAND).of(p1), "still in hand");
        assert_eq!(game.mana_pool(p1), mana![U], "nothing was paid");
        Ok(())
    }

    #[test]
    fn a_sorcery_speed_card_cannot_be_suspended_while_the_stack_is_not_empty() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ANCESTRAL_VISION, LIGHTNING_BOLT]).mana_pool(mana![U, R]),
            P2,
        ]);
        let [vision] = game.player(p1).cards_in(HAND).exactly::<1>(ANCESTRAL_VISION)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

        game.play([p1.cast(bolt).targeting(p2)])?;
        assert!(game.stack().has(LIGHTNING_BOLT), "the stack is not empty");
        game.act(p1, actions::Action::Suspend(*vision))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotSuspend { card: *vision }),
            "116.2f/702.62a: a sorcery could not begin to be cast while the stack is not empty"
        );
        assert!(game.card(vision).is_in(HAND).of(p1), "still in hand");
        assert_eq!(game.mana_pool(p1), mana![U], "only the bolt was paid for");
        Ok(())
    }
}
