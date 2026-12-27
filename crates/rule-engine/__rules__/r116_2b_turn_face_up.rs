use bevy::prelude::{Commands, MessageReader, MessageWriter, ParamSet};

use crate::Attempt;
use crate::actions;
use crate::datalog;
use crate::events;
use crate::rules;
use crate::stack;

/// 116.2b Turning a face-down creature face up is a special action. A player can take this action
/// any time they have priority. See rule 708, “Face-Down Spells and Permanents.”
///
/// # See also
///
/// 116.3. If a player takes a special action, that player receives priority afterward.
///
/// 702.37e Any time you have priority, you may turn a face-down permanent you control with a
/// morph ability face up. This is a special action; it doesn’t use the stack (see rule 116). To
/// do this, show all players what the permanent’s morph cost would be if it were face up, pay
/// that cost, then turn the permanent face up. (If the permanent wouldn’t have a morph cost if
/// it were face up, it can’t be turned face up this way.) The morph effect on it ends, and it
/// regains its normal characteristics. Any abilities relating to the permanent entering the
/// battlefield don’t trigger when it’s turned face up and don’t have any effect, because the
/// permanent has already entered the battlefield.
///
/// 702.168d Any time you have priority, you may turn a face-down permanent you control with a
/// disguise ability face up. This is a special action; it doesn’t use the stack (see rule 116).
/// To do this, show all players what the permanent’s disguise cost would be if it were face up,
/// pay that cost, then turn the permanent face up. (If the permanent wouldn’t have a disguise
/// cost if it were face up, it can’t be turned face up this way.) The disguise effect on it
/// ends, and it regains its normal characteristics. Any abilities relating to the permanent
/// entering the battlefield don’t trigger when it’s turned face up and don’t have any effect,
/// because the permanent has already entered the battlefield.
///
/// 708.7. The ability or rules that allow a permanent to be face down may also allow the
/// permanent’s controller to turn it face up. Spells normally can’t be turned face up.
///
/// # Notes
///
/// The legality asked here (`Solver::turn_face_up_legality`) is the same one the legal-action
/// listing and the test oracle ask, so the three agree: priority, controlled, face down, a morph
/// cost on the printed card, and the mana to pay it. Showing the cost (702.37e: “show all
/// players what the permanent’s morph cost would be”) is information only in this engine: the
/// printed definition stays on the permanent while it is face down. Payment is
/// `pay_total_cost` from the mana pool, as for other costs outside a cast; a player who holds
/// priority can activate a mana ability first (605.3a: “A player may activate an activated mana
/// ability whenever they have priority”), so no mid-payment activation is built.
///
/// 702.37f If a permanent’s morph cost includes X, other abilities of that permanent may also
/// refer to X. The value of X in those abilities is equal to the value of X chosen as the morph
/// special action was taken.
///
/// A morph cost with X is not modelled yet: `turn_face_up_legality` refuses it
/// (`Why::NotPerformable`) until the X choice exists (702.168e is the same gap for disguise).
/// A permanent with more than one face-down ability pays the first one listed on its printed
/// card; 702.37e speaks of “the permanent’s morph cost” in the singular and no pool card has
/// two. The cause written on the event is the ability’s own (`FaceDownAbility::turn_up_cause`:
/// the granting keyword's id, stamped on its turn-up half), so no rule here names a keyword.
pub fn r116_2b_turn_face_up(
    mut actions: MessageReader<actions::PlayerAction>,
    mut rejected: MessageWriter<actions::Rejected>,
    mut turns: MessageWriter<Attempt<events::TurnFaceUp>>,
    mut commands: Commands,
    mut sets: ParamSet<(stack::CostPayment<'_, '_>, rules::Rules<'_, '_>)>,
) {
    for action in actions.read() {
        let actions::Action::TurnFaceUp(permanent) = &action.action else {
            continue;
        };
        let permanent = *permanent;
        let legality = {
            let rules = sets.p1();
            datalog::Solver::turn_face_up_legality(&rules, permanent, action.player)
        };
        if legality != rules::Legality::Legal {
            bevy::log::trace!(
                target: "verdigris::116.2b",
                ?permanent,
                player = ?action.player,
                ?legality,
                "702.37e: cannot turn face up"
            );
            rejected.write(actions::Rejected::CannotTurnFaceUp { permanent });
            continue;
        }
        let ability = {
            let rules = sets.p1();
            rules
                .definitions
                .get(permanent)
                .ok()
                .and_then(|definition| definition.face_down_abilities().into_iter().next())
        };
        let Some(ability) = ability else {
            rejected.write(actions::Rejected::CannotTurnFaceUp { permanent });
            continue;
        };
        let paid = sets.p0().pay_total_cost(
            &mut commands,
            permanent,
            &stack::UnpaidCost {
                mana: ability.turn_up_cost,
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
                target: "verdigris::116.2b",
                ?permanent,
                player = ?action.player,
                "702.37e: the morph cost could not be paid"
            );
            rejected.write(actions::Rejected::CannotTurnFaceUp { permanent });
            continue;
        }
        turns.write(Attempt(events::TurnFaceUp {
            permanent,
            cause: ability.turn_up_cause,
            counters: Vec::new(),
        }));
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::actions;
    use crate::cards;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn without_the_morph_cost_turning_face_up_is_not_listed_as_legal_and_is_refused() -> TestResult
    {
        let morph =
            vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId("702.37a/morph"));
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([ZOETIC_CAVERN]).mana_pool(mana![3]), P2]);
        let [cavern] = game.player(p1).cards_in(HAND).exactly::<1>(ZOETIC_CAVERN)?;
        game.play([
            p1.cast_in_form(cavern, morph).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [on_battlefield] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ZOETIC_CAVERN)?;
        assert!(
            game.has::<cards::FaceDown>(*on_battlefield),
            "cast face down"
        );
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "the cast cost was paid"
        );

        game.app.update();
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert!(
            legal.actions.contains(&(
                actions::Action::TurnFaceUp(*on_battlefield),
                rules::Legality::Illegal(vec![rules::Why::Restriction(
                    events::turn_face_up::CANNOT_PAY
                )]),
            )),
            "702.37e: pay that cost — without the mana it is not listed as legal, got {:?}",
            legal.actions
        );
        game.assert_legal_actions_agree()?;

        game.act(p1, actions::Action::TurnFaceUp(*on_battlefield))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotTurnFaceUp {
                permanent: *on_battlefield
            }),
            "702.37e: refused without the morph cost"
        );
        assert!(
            game.has::<cards::FaceDown>(*on_battlefield),
            "still face down"
        );
        Ok(())
    }

    #[test]
    fn without_the_disguise_cost_turning_face_up_is_not_listed_as_legal_and_is_refused()
    -> TestResult {
        let disguise = vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId(
            "702.168a/disguise",
        ));
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([ALLEY_ASSAILANT]).mana_pool(mana![3]), P2]);
        let [alley] = game.player(p1).cards_in(HAND).exactly::<1>(ALLEY_ASSAILANT)?;
        game.play([
            p1.cast_in_form(alley, disguise).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALLEY_ASSAILANT)?;
        assert!(
            game.has::<cards::FaceDown>(*on_battlefield),
            "cast face down"
        );
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "the disguise cast cost was paid"
        );

        game.app.update();
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert!(
            legal.actions.contains(&(
                actions::Action::TurnFaceUp(*on_battlefield),
                rules::Legality::Illegal(vec![rules::Why::Restriction(
                    events::turn_face_up::CANNOT_PAY
                )]),
            )),
            "702.168d: pay that cost \u{2014} without the mana it is not listed as legal, got {:?}",
            legal.actions
        );
        game.assert_legal_actions_agree()?;

        game.act(p1, actions::Action::TurnFaceUp(*on_battlefield))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotTurnFaceUp {
                permanent: *on_battlefield
            }),
            "702.168d: refused without the disguise cost"
        );
        assert!(
            game.has::<cards::FaceDown>(*on_battlefield),
            "still face down"
        );
        Ok(())
    }

    #[test]
    fn a_face_down_permanent_without_a_morph_cost_cannot_be_turned_face_up() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WIND_DRAKE]).hand([CYBER_CONVERSION]).mana_pool(mana![U, U, 2]),
            P2,
        ]);
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        let [conversion] = game.player(p1).cards_in(HAND).exactly::<1>(CYBER_CONVERSION)?;
        game.play([
            p1.cast(conversion).targeting(drake).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(
            game.has::<cards::FaceDown>(*drake),
            "turned face down by an effect"
        );
        assert_eq!(
            game.mana_pool(p1),
            mana![2],
            "mana left to (try to) pay with"
        );

        game.app.update();
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert!(
            !legal.actions.iter().any(|(action, _)| *action == actions::Action::TurnFaceUp(*drake)),
            "702.37e: no morph cost if it were face up, so not listed, got {:?}",
            legal.actions
        );

        game.act(p1, actions::Action::TurnFaceUp(*drake))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotTurnFaceUp { permanent: *drake }),
            "702.37e: it can’t be turned face up this way"
        );
        assert!(game.has::<cards::FaceDown>(*drake), "still face down");
        assert_eq!(game.mana_pool(p1), mana![2], "nothing was paid");
        Ok(())
    }

    #[test]
    fn a_face_down_spell_on_the_stack_cannot_be_turned_face_up() -> TestResult {
        let morph =
            vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId("702.37a/morph"));
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([ZOETIC_CAVERN]).mana_pool(mana![3, 2]), P2]);
        let [cavern] = game.player(p1).cards_in(HAND).exactly::<1>(ZOETIC_CAVERN)?;
        game.play([p1.cast_in_form(cavern, morph)])?;
        let [on_stack] = game.stack().exactly::<1>(ZOETIC_CAVERN)?;
        assert!(game.has::<cards::FaceDown>(*on_stack), "a face-down spell");

        game.app.update();
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert!(
            !legal
                .actions
                .iter()
                .any(|(action, _)| *action == actions::Action::TurnFaceUp(*on_stack)),
            "708.7: spells normally can’t be turned face up, got {:?}",
            legal.actions
        );
        game.act(p1, actions::Action::TurnFaceUp(*on_stack))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotTurnFaceUp {
                permanent: *on_stack
            })
        );
        assert!(
            game.has::<cards::FaceDown>(*on_stack),
            "still face down on the stack"
        );
        assert_eq!(game.mana_pool(p1), mana![2], "nothing was paid");
        Ok(())
    }

    #[test]
    fn turning_face_up_on_an_opponents_turn_with_a_spell_on_the_stack_keeps_priority() -> TestResult
    {
        let morph =
            vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId("702.37a/morph"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([FOREST, FOREST]).hand([ZOETIC_CAVERN]).mana_pool(mana![3]),
            P2.battlefield([MOUNTAIN, MOUNTAIN, ISLAND]).hand([DIVINATION]),
        ]);
        let [cavern] = game.player(p1).cards_in(HAND).exactly::<1>(ZOETIC_CAVERN)?;
        let [forest_1, forest_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(FOREST)?;
        let [mountain_1, mountain_2] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(MOUNTAIN)?;
        let [island] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(ISLAND)?;
        let [divination] = game.player(p2).cards_in(HAND).exactly::<1>(DIVINATION)?;
        game.play([
            p1.cast_in_form(cavern, morph).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [on_battlefield] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ZOETIC_CAVERN)?;
        assert!(
            game.has::<cards::FaceDown>(*on_battlefield),
            "cast face down"
        );

        for _ in 0..80 {
            if game.turn().active == p2.id && game.turn().step == turns::Step::PrecombatMain {
                break;
            }
            game.pass_priority()?;
        }
        assert_eq!(game.turn().active, p2.id, "reached the opponent’s turn");
        assert_eq!(game.turn().step, turns::Step::PrecombatMain);
        assert_eq!(game.priority_player(), Some(p2.id));

        game.play([
            p2.activate_ability(mountain_1.ability()),
            p2.activate_ability(mountain_2.ability()),
            p2.activate_ability(island.ability()),
            p2.cast(divination).pass_priority(),
        ])?;
        assert!(game.stack().has(DIVINATION), "the stack is not empty");
        assert_eq!(game.priority_player(), Some(p1.id));
        for forest in [forest_1, forest_2] {
            game.act(
                p1,
                actions::Action::ActivateManaAbility {
                    source: forest.into(),
                    produces: cards::ManaType::from(cards::Color::Green),
                },
            )?;
        }
        game.app.update();
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert!(
            legal.actions.contains(&(
                actions::Action::TurnFaceUp(*on_battlefield),
                rules::Legality::Legal,
            )),
            "116.2b: any time they have priority, got {:?}",
            legal.actions
        );
        let rejections_before = game.rejection_count();
        game.play([p1.turn_face_up(on_battlefield)])?;
        assert_eq!(
            game.rejection_count(),
            rejections_before,
            "turning face up was accepted"
        );
        assert!(
            !game.has::<cards::FaceDown>(*on_battlefield),
            "702.37e: face up, a land again"
        );
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "the morph cost was paid"
        );
        assert!(
            game.stack().has(DIVINATION),
            "702.37e: it doesn’t use the stack"
        );
        assert_eq!(
            game.priority_player(),
            Some(p1.id),
            "116.3: that player receives priority afterward"
        );

        for _ in 0..8 {
            if game.stack().count() == 0 {
                break;
            }
            game.pass_priority()?;
        }
        assert_eq!(game.stack().count(), 0, "Divination then resolves");
        assert_eq!(
            game.player(p2).cards_in(HAND).count(),
            3,
            "the draw step plus Divination’s two cards"
        );
        Ok(())
    }

    #[test]
    fn without_the_megamorph_cost_turning_face_up_is_not_listed_as_legal_and_is_refused()
    -> TestResult {
        let megamorph = vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId(
            "702.37b/megamorph",
        ));
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([AINOK_SURVIVALIST]).mana_pool(mana![3]), P2]);
        let [ainok] = game.player(p1).cards_in(HAND).exactly::<1>(AINOK_SURVIVALIST)?;
        game.play([
            p1.cast_in_form(ainok, megamorph).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(AINOK_SURVIVALIST)?;
        assert!(
            game.has::<cards::FaceDown>(*on_battlefield),
            "cast face down"
        );

        game.app.update();
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert!(
            legal.actions.contains(&(
                actions::Action::TurnFaceUp(*on_battlefield),
                rules::Legality::Illegal(vec![rules::Why::Restriction(
                    events::turn_face_up::CANNOT_PAY
                )]),
            )),
            "702.37b: pay its megamorph cost \u{2014} without the mana it is not listed as legal, got {:?}",
            legal.actions
        );
        game.assert_legal_actions_agree()?;

        game.act(p1, actions::Action::TurnFaceUp(*on_battlefield))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotTurnFaceUp {
                permanent: *on_battlefield
            }),
            "702.37b: refused without the megamorph cost"
        );
        assert!(
            game.has::<cards::FaceDown>(*on_battlefield),
            "still face down"
        );
        Ok(())
    }
}
