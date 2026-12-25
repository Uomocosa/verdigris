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

/// 116.2h A player who has a card with foretell in their hand may pay {2} and exile that card
/// face down. This is a special action. A player may take this action any time they have
/// priority during their turn. See rule 702.143, “Foretell.”
///
/// # Notes
///
/// The legality asked here (`Solver::foretell_legality`) is the same one the legal-action
/// listing and the test oracle ask, so the three agree, as in `r116_2b_turn_face_up` and
/// `r116_2k_plot_special_action`. Unlike plot, there is no main-phase or empty-stack condition:
/// 116.2h says “any time they have priority during their turn” (702.143a), so foretelling is
/// allowed in response to spells and abilities (Scryfall ruling 2021-02-05). The exiled card
/// is face down (406.3); that status is the `FORETOLD` designation on the new object (see the
/// keyword file’s `# Notes` for why it is not the battlefield `FaceDown` status).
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
        let legality = {
            let rules = sets.p1();
            datalog::Solver::foretell_legality(&rules, card, action.player)
        };
        if legality != rules::Legality::Legal {
            bevy::log::trace!(
                target: "verdigris::116.2h",
                ?card,
                player = ?action.player,
                ?legality,
                "702.143a: cannot foretell"
            );
            rejected.write(actions::Rejected::CannotForetell { card });
            continue;
        }
        let paid = sets.p0().pay_total_cost(
            &mut commands,
            card,
            &stack::UnpaidCost {
                mana: vocabulary::cost![2],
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
                target: "verdigris::116.2h",
                ?card,
                player = ?action.player,
                "702.143a: the {{2}} could not be paid"
            );
            rejected.write(actions::Rejected::CannotForetell { card });
            continue;
        }
        let Some(exile) = sets.p1().zones.find(EXILE, None) else {
            rejected.write(actions::Rejected::CannotForetell { card });
            continue;
        };
        let Some(from) = sets
            .p1()
            .entities
            .get(card)
            .ok()
            .and_then(|found| found.get::<zones::InZone>().copied())
        else {
            rejected.write(actions::Rejected::CannotForetell { card });
            continue;
        };
        foretells.write(Did(events::Foretell {
            card,
            player: action.player,
        }));
        sets.p0().announcer.zone_moves.write(Attempt(events::MoveToZone {
            exiled_by: None,
            object: card,
            to: exile,
            from: Some(*from),
            cause: events::Foretell::ID,
            counters: Vec::new(),
            is_entering_tapped: false,
            enters_face: None,
            then: Some(Box::new(
                vocabulary::card_text::becomes(vocabulary::keywords::foretell::FORETOLD)
                    .object_from(vocabulary::terms::ArgRef::NewObjectIn {
                        object: events::MoveToZone::OBJECT,
                        zone: events::MoveToZone::TO,
                    })
                    & vocabulary::card_text::becomes(vocabulary::FACE_DOWN).object_from(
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
    use crate::BATTLEFIELD;
    use crate::EXILE;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::actions;
    use crate::cards;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use crate::turns;

    const FORETELL_FORM: vocabulary::terms::CastForm = vocabulary::terms::CastForm::Alternative(
        vocabulary::terms::KeywordId("702.143a/foretell"),
        0,
    );
    const FORETOLD: vocabulary::terms::Designation = vocabulary::keywords::foretell::FORETOLD;
    const FACE_DOWN: vocabulary::terms::Designation = vocabulary::FACE_DOWN;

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

    #[test]
    fn foretelling_without_two_mana_is_not_listed_as_legal_and_is_refused() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([SAW_IT_COMING]).mana_pool(mana![U]), P2]);
        let [saw] = game.player(p1).cards_in(HAND).exactly::<1>(SAW_IT_COMING)?;

        game.app.update();
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert!(
            legal.actions.contains(&(
                actions::Action::Foretell(*saw),
                rules::Legality::Illegal(vec![rules::Why::Restriction(
                    events::foretell::CANNOT_PAY
                )]),
            )),
            "702.143a: pay {{2}} \u{2014} without it is not listed as legal, got {:?}",
            legal.actions
        );
        game.assert_legal_actions_agree()?;

        game.act(p1, actions::Action::Foretell(*saw))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotForetell { card: *saw }),
            "702.143a: refused without {{2}}"
        );
        assert!(game.card(saw).is_in(HAND).of(p1), "still in hand");
        assert_eq!(game.mana_pool(p1), mana![U], "nothing was paid");
        Ok(())
    }

    #[test]
    fn foretelling_on_an_opponents_turn_is_refused() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder()
            .turn(2, turns::Step::PrecombatMain)
            .players([P1.hand([SAW_IT_COMING]).mana_pool(mana![2]), P2.active()]);
        let [saw] = game.player(p1).cards_in(HAND).exactly::<1>(SAW_IT_COMING)?;

        game.play([p2.pass_priority()])?;
        game.act(p1, actions::Action::Foretell(*saw))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotForetell { card: *saw }),
            "116.2h: any time they have priority during their turn"
        );
        assert!(game.card(saw).is_in(HAND).of(p1), "still in hand");
        assert_eq!(game.mana_pool(p1), mana![2], "nothing was paid");
        Ok(())
    }

    #[test]
    fn foretelling_with_a_non_empty_stack_is_allowed() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([SAW_IT_COMING, LIGHTNING_BOLT]).mana_pool(mana![2, R]),
            P2,
        ]);
        let [saw] = game.player(p1).cards_in(HAND).exactly::<1>(SAW_IT_COMING)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

        game.play([p1.cast(bolt).targeting(p2)])?;
        assert!(game.stack().has(LIGHTNING_BOLT), "the stack is not empty");
        let rejections_before = game.rejection_count();
        game.play([p1.foretell(saw)])?;

        let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(SAW_IT_COMING)?;
        assert!(
            game.get::<cards::Designations>(*exiled).is_some_and(|held| held.contains(FORETOLD)),
            "116.2h: any time they have priority during their turn, even in response"
        );
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "702.143a: pay {{2}} (the bolt was paid for separately)"
        );
        assert!(
            game.stack().has(LIGHTNING_BOLT),
            "the bolt is still on the stack"
        );
        assert_eq!(
            game.rejection_count(),
            rejections_before,
            "702.143a: foretelling was accepted"
        );
        Ok(())
    }

    #[test]
    fn a_foretold_card_can_be_cast_next_turn_for_its_foretell_cost() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([ISLAND, ISLAND]).hand([SAW_IT_COMING]).mana_pool(mana![2]),
            P2.battlefield([MOUNTAIN]).hand([LIGHTNING_BOLT]),
        ]);
        let [island_1, island_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISLAND)?;
        let [mountain] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
        let [saw] = game.player(p1).cards_in(HAND).exactly::<1>(SAW_IT_COMING)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.foretell(saw)])?;
        let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(SAW_IT_COMING)?;

        for _ in 0..200 {
            if game.turn().number == 3 && game.turn().step == turns::Step::PrecombatMain {
                break;
            }
            game.pass_priority()?;
        }
        assert_eq!(game.turn().number, 3, "reached P1’s next turn");
        assert_eq!(game.turn().step, turns::Step::PrecombatMain);

        game.play([p1.pass_priority()])?;
        game.play([p2.activate_ability(mountain.ability())])?;
        game.play([p2.cast(bolt).targeting(p1)])?;
        let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;

        game.act(
            p1,
            actions::Action::from_cast_in_form(*exiled, vocabulary::terms::CastForm::Normal),
        )?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotCast { spell: *exiled }),
            "702.143a: from exile only by paying its foretell cost (601.2b announcement)"
        );
        assert!(
            game.card(exiled).is_in(EXILE).of(p1),
            "still foretold in exile"
        );

        game.play([p2.pass_priority()])?;
        game.play([p1.activate_ability(island_1.ability())])?;
        game.play([p1.activate_ability(island_2.ability())])?;
        game.play([p1.cast_in_form(exiled, FORETELL_FORM).targeting(bolt_on_stack)])?;
        let [saw_on_stack] = game.stack().exactly::<1>(SAW_IT_COMING)?;
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "702.143a: paying its foretell cost {{1}}{{U}}"
        );
        let _ = saw_on_stack;
        game.play([
            p1.pass_priority(),
            p2.pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(
            game.life(p1),
            20,
            "702.143a: Saw It Coming counters the Bolt"
        );
        assert!(
            game.player(p2).cards_in(GRAVEYARD).has(LIGHTNING_BOLT),
            "the countered Bolt is in P2’s graveyard"
        );
        assert!(
            game.player(p1).cards_in(GRAVEYARD).has(SAW_IT_COMING),
            "the foretold Saw It Coming resolved and is in P1’s graveyard"
        );
        assert!(
            game.is_tapped(island_1),
            "702.143a: one Island paid part of {{1}}{{U}}"
        );
        assert!(
            game.is_tapped(island_2),
            "702.143a: the other Island paid part of {{1}}{{U}}"
        );
        Ok(())
    }

    #[test]
    fn a_foretold_card_cannot_be_cast_on_the_turn_it_was_foretold() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([SAW_IT_COMING]).mana_pool(mana![2, U, U]), P2]);
        let [saw] = game.player(p1).cards_in(HAND).exactly::<1>(SAW_IT_COMING)?;
        game.play([p1.foretell(saw)])?;
        let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(SAW_IT_COMING)?;

        game.act(
            p1,
            actions::Action::from_cast_in_form(*exiled, FORETELL_FORM),
        )?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotCast { spell: *exiled }),
            "702.143a: cast that card after the current turn has ended"
        );
        assert!(
            game.card(exiled).is_in(EXILE).of(p1),
            "still foretold in exile"
        );
        Ok(())
    }
}
