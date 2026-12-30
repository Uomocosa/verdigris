use std::collections::HashMap;

use bevy::prelude::Entity;

use crate::rules;
use crate::stack;

#[rustfmt::skip]
pub fn eval_with_proposal<E: magic_vocabulary::logic::event::Event>(
    answers: &rules::Rules,
    condition: &rules::Condition,
    event: &E,
    viewpoint: Option<Entity>,
    proposal: Option<&HashMap<Entity, u32>>,
    look_back: bool,
) -> bool {
    let entity = |reference: &rules::ArgRef| answers.resolve(*reference, event).and_then(|value| value.entity().or_else(|| value.player().map(|player| *player)));
    let state = answers.state.single().ok();
    let eval = |inner: &rules::Condition| {
        answers.eval_with_proposal(inner, event, viewpoint, proposal, look_back)
    };
    let characteristic = |c: rules::Characteristic, comparison: &rules::Comparison| {
        answers.eval_characteristic(c, comparison.clone(), event, viewpoint, look_back)
    };
    match condition {
        rules::Condition::Has(component) => answers.eval_has(component, viewpoint, look_back),
        rules::Condition::HasKeyword(id) => answers.eval_has_keyword(*id, viewpoint, look_back),
        rules::Condition::HasDesignation(d) => answers.eval_has_designation(*d, viewpoint),
        rules::Condition::NameIs(name) => answers.eval_name_is(name, viewpoint),
        rules::Condition::ChosenNameOf(reference) => answers.eval_chosen_name_of(*reference, event, viewpoint),
        rules::Condition::SameNameAs(reference) => answers.eval_same_name_as(*reference, event, viewpoint),
        rules::Condition::ArgLitUpOn(amount, reference) => answers.eval_is_lit_up_on(*amount, *reference, event),
        rules::Condition::PointsTo(component, reference) => answers.eval_points_to(component, *reference, event, viewpoint),
        rules::Condition::LinkedTo(d, r) => answers.eval_linked_to(*d, *r, event, viewpoint),
        rules::Condition::Is(reference) => match answers.resolve(*reference, event) {
            Some(rules::ArgValue::Entities(elements)) => {
                viewpoint.is_some_and(|subject| elements.contains(&subject))
            }
            _ => entity(reference) == viewpoint,
        },
        rules::Condition::CardType(card) => answers.eval_card_type(*card, viewpoint, look_back),
        rules::Condition::Color(color) => answers.eval_color(*color, viewpoint, look_back),
        rules::Condition::Subtype(subtype) => answers.eval_subtype(*subtype, viewpoint, look_back),
        rules::Condition::Supertype(supertype) => answers.eval_supertype(*supertype, viewpoint),
        rules::Condition::Spell => answers.eval_spell(viewpoint),
        rules::Condition::RepresentedByCard => viewpoint.is_some_and(|s| answers.entities.get(s).is_ok_and(|e| e.get::<stack::SpellCopy>().is_none() && e.get::<stack::CardCopy>().is_none())),
        rules::Condition::IsOneOfThesePlayers(set) => answers.eval_is_one_of_these_players(*set, event, viewpoint), rules::Condition::ControlledByTarget(_) => false,
        rules::Condition::ControlledBy(set) => answers.eval_controlled_by(*set, event, viewpoint),
        rules::Condition::OwnedBy(set) => answers.eval_owned_by(*set, event, viewpoint),
        rules::Condition::Enchanted => answers.eval_enchanted(event, viewpoint),
        rules::Condition::Characteristic(c, comparison) => characteristic(*c, comparison),
        rules::Condition::PlayerValue(quantity, comparison) => answers.eval_player_value(*quantity, comparison, event, viewpoint, look_back),
        rules::Condition::Of(reference, inner) => match answers.resolve(*reference, event) {
            Some(rules::ArgValue::Entities(elements)) => elements.iter().all(|candidate| {
                answers.eval_with_proposal(inner, event, Some(*candidate), proposal, look_back)
            }),
            _ => entity(reference).is_some_and(|candidate| {
                answers.eval_with_proposal(inner, event, Some(candidate), proposal, look_back)
            }),
        },
        rules::Condition::Each(set, inner) => answers.eval_each(*set, inner, event),
        rules::Condition::AnyPlayer(set, inner) => answers.eval_any_player(*set, inner, event),
        rules::Condition::All(conditions) => conditions.iter().all(&eval),
        rules::Condition::Any(conditions) => conditions.iter().any(&eval),
        rules::Condition::Not(inner) => !eval(inner),
        rules::Condition::True => true,
        rules::Condition::InZone(zone, reference) => answers.eval_in_zone(*zone, *reference, event, viewpoint),
        rules::Condition::ZoneIs(zone) => answers.eval_zone_is(*zone, viewpoint),
        rules::Condition::InZoneOf(zone, players) => answers.eval_in_zone_of(*zone, *players, event, viewpoint),
        rules::Condition::StepIs(step) => state.is_some_and(|state| state.turn.step == *step),
        rules::Condition::DayNightIs(day_night) => answers.eval_day_night(*day_night),
        rules::Condition::FaceIs(face) => answers.eval_face_is(*face, viewpoint),
        rules::Condition::StackEmpty => answers.eval_stack_empty(),
        rules::Condition::CouldBeginToCast => answers.eval_could_begin_to_cast(event, viewpoint, look_back),
        rules::Condition::ActivePlayer(reference) => {
            entity(reference).is_some_and(|holder| state.is_some_and(|s| *s.turn.active == holder))
        }
        rules::Condition::HasPriority(reference) => entity(reference).is_some_and(|holder| {
            state.is_some_and(|s| s.priority.holder.is_some_and(|id| *id == holder))
        }),
        rules::Condition::LandPlayAvailable(who) => answers.eval_land_play_available(*who, event),
        rules::Condition::CountOf(_, _)
        | rules::Condition::ArgAmount(_, _)
        | rules::Condition::Count(_, _)
        | rules::Condition::ArgCounter(_, _)
        | rules::Condition::ArgAtLeastRemainingToughness(_) => {
            answers.eval_count_condition(condition, event, viewpoint, look_back)
        }
        #[rustfmt::skip]
        rules::Condition::ThisWay => answers.eval_this_way(event),
        rules::Condition::CausedBy(cause) => E::args().iter().any(|id| event.arg(*id) == Some(rules::ArgValue::Event(*cause))),
        rules::Condition::Happened(pattern, window) => answers.eval_happened(pattern, *window, event, viewpoint),
        rules::Condition::EventIs(id, holder) => answers.eval_event_is(*id, *holder, event, viewpoint),
        rules::Condition::Defines(named) => answers.eval_defines(named, event, viewpoint),
        rules::Condition::EachAssigned(filter, definition) => {
            answers.eval_each_assigned(filter, definition, event, proposal)
        }
        rules::Condition::PaidAlternativeCost(id, instance) => answers.paid_alternative_cost(*id, *instance, viewpoint),
        rules::Condition::CastFromZone(zone) => answers.was_cast_from(*zone, viewpoint),
        rules::Condition::PaidAdditionalCost(id, instance) => answers.paid_additional_cost(*id, *instance, viewpoint), rules::Condition::EnteringChoiceMade(id, instance) => answers.entering_choice_count(*id, *instance, viewpoint) > 0,
        rules::Condition::ChosenVariable(variable, comparison) => answers.chosen_variable(*variable, comparison, viewpoint),
        rules::Condition::Bracketed(inner) => {
            let removed = entity(&rules::ArgRef::from(magic_vocabulary::THIS))
                .is_some_and(|source| answers.bracketed_text_removed(source));
            !removed && eval(inner)
        }
        #[rustfmt::skip]
        c @ (rules::Condition::ActivationIsManaAbility(_)
        | rules::Condition::ActivationTiming(_, _)
        | rules::Condition::ActivationPermanentKind(_, _)
        | rules::Condition::ActivationLimitIs(_, _)
        | rules::Condition::ActivationWasUsed(_, _)
        | rules::Condition::ControllerIs(_)) => answers.eval_activation_condition(c, event, viewpoint),
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::cards;
    use crate::counters;
    use crate::effects;
    use crate::events;
    use crate::keywords;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use crate::turns;
    use crate::zones;

    use super::eval_with_proposal;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let event = TestRule {
            attacker: *bears,
            player: p1.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(eval_with_proposal(
                    &answers,
                    &rules::Condition::True,
                    &event,
                    None,
                    None,
                    false,
                ));
                let each_assigned = rules::Condition::EachAssigned(
                    Box::new(magic_vocabulary::card_text::permanent()),
                    magic_vocabulary::LETHAL_DAMAGE.named().unwrap(),
                );
                assert!(!eval_with_proposal(
                    &answers,
                    &each_assigned,
                    &event,
                    None,
                    None,
                    false,
                ));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn zone_is_matches_zone_entities() {
        let (mut game, [p1, _p2]) = MockGame::new([P1, P2]);
        let battlefield = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let hand = game.zone_entity(p1, HAND).unwrap();
        let event = TestRule {
            attacker: battlefield,
            player: p1.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(answers.eval_zone_is(*BATTLEFIELD, Some(battlefield)));
                assert!(!answers.eval_zone_is(*BATTLEFIELD, Some(hand)));
                assert!(answers.eval_with_proposal(
                    &rules::Condition::ZoneIs(*BATTLEFIELD),
                    &event,
                    Some(battlefield),
                    None,
                    false,
                ));
                assert!(!answers.eval_with_proposal(
                    &rules::Condition::ZoneIs(*BATTLEFIELD),
                    &event,
                    Some(hand),
                    None,
                    false,
                ));
            })
            .unwrap();
    }

    #[test]
    fn eval_answers_basic_conditions() -> TestResult {
        let (mut game, [_p1, p2]) = MockGame::new([P1, P2.battlefield_tapped([GRIZZLY_BEARS])]);
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let tapped = TestRule {
            attacker: *bears,
            player: p2.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(answers.eval(
                    &rules::has::<cards::Tapped>().of(TestRule::ATTACKER),
                    &tapped,
                    None,
                ));
                assert!(
                    answers.eval(
                        &rules::count(magic_vocabulary::card_text::card_type(
                            cards::CardType::Creature
                        ))
                        .is(rules::exactly(25)),
                        &tapped,
                        None,
                    )
                );
                assert!(
                    !answers.eval(
                        &rules::count(magic_vocabulary::card_text::card_type(
                            cards::CardType::Creature
                        ))
                        .is(rules::exactly(24)),
                        &tapped,
                        None,
                    )
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn has_tapped_is_false_on_an_untapped_creature() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let attack = TestRule {
            attacker: *bears,
            player: p1.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(!answers.eval(
                    &rules::has::<cards::Tapped>().of(TestRule::ATTACKER),
                    &attack,
                    None,
                ));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn awake_and_airborne_holds_for_an_untapped_flyer() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([WIND_DRAKE]), P2]);
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        game.app.update();
        let attack = TestRule {
            attacker: *drake,
            player: p1.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let awake_and_airborne = (!rules::has::<cards::Tapped>()
                    & rules::has_keyword(keywords::flying().id))
                .of(TestRule::ATTACKER);
                assert!(answers.eval(&awake_and_airborne, &attack, None));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn awake_and_airborne_fails_for_a_tapped_flyer() -> TestResult {
        let (mut game, [_p1, p2]) = MockGame::new([P1, P2.battlefield_tapped([WIND_DRAKE])]);
        let [drake] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        game.app.update();
        let attack = TestRule {
            attacker: *drake,
            player: p2.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let awake_and_airborne = (!rules::has::<cards::Tapped>()
                    & rules::has_keyword(keywords::flying().id))
                .of(TestRule::ATTACKER);
                assert!(!answers.eval(&awake_and_airborne, &attack, None));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn tapped_or_flying_matches_either_side() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield_tapped([GRIZZLY_BEARS]),
        ]);
        let [resting] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [tapped] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let rest = TestRule {
            attacker: *resting,
            player: p1.id,
        };
        let tap = TestRule {
            attacker: *tapped,
            player: p2.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let tapped_or_flying = (rules::has::<cards::Tapped>()
                    | rules::has_keyword(keywords::flying().id))
                .of(TestRule::ATTACKER);
                assert!(!answers.eval(&tapped_or_flying, &rest, None));
                assert!(answers.eval(&tapped_or_flying, &tap, None));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn power_at_least_three_rejects_two_and_accepts_three() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2.battlefield([WATCHWOLF])]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [wolf] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
        game.app.update();
        let small = TestRule {
            attacker: *bears,
            player: p1.id,
        };
        let big_attack = TestRule {
            attacker: *wolf,
            player: p2.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let big = rules::power().of(TestRule::ATTACKER).is(rules::Value(3).or_more());
                assert!(!answers.eval(&big, &small, None));
                assert!(answers.eval(&big, &big_attack, None));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn other_condition_reads_the_other_entity() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([WIND_DRAKE]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [drake] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        game.app.update();
        let bears_blocked = events::DeclareBlocker {
            blocker: *bears,
            attacker: *drake,
            player: p1.id,
        };
        let drake_blocked = events::DeclareBlocker {
            blocker: *drake,
            attacker: *bears,
            player: p2.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let attacker_flies =
                    rules::has_keyword(keywords::flying().id).of(events::DeclareBlocker::ATTACKER);
                assert!(answers.eval(&attacker_flies, &bears_blocked, None));
                assert!(!answers.eval(&attacker_flies, &drake_blocked, None));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn other_condition_without_other_is_false() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([WIND_DRAKE]), P2]);
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        game.app.update();
        let attack = TestRule {
            attacker: *drake,
            player: p1.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let missing = rules::has_keyword(keywords::flying().id).of(rules::ArgId("missing"));
                assert!(!answers.eval(&missing, &attack, None));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn points_to_owner_matches_the_ctx_player() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let attack = TestRule {
            attacker: *bears,
            player: p1.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let owned_by_player =
                    rules::points_to::<cards::Owner>(TestRule::PLAYER).of(TestRule::ATTACKER);
                assert!(answers.eval(&owned_by_player, &attack, None));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn points_to_owner_is_false_for_another_player() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let attack = TestRule {
            attacker: *bears,
            player: p2.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let owned_by_player =
                    rules::points_to::<cards::Owner>(TestRule::PLAYER).of(TestRule::ATTACKER);
                assert!(!answers.eval(&owned_by_player, &attack, None));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn points_to_without_the_component_is_false() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let attack = TestRule {
            attacker: *bears,
            player: p1.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let blocking_player =
                    rules::points_to::<cards::Blocking>(TestRule::PLAYER).of(TestRule::ATTACKER);
                assert!(!answers.eval(&blocking_player, &attack, None));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn card_type_matches_a_land_and_rejects_a_creature() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST, GRIZZLY_BEARS]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let cast_forest = TestRule {
            attacker: *forest,
            player: p1.id,
        };
        let cast_bears = TestRule {
            attacker: *bears,
            player: p1.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let is_land = TestRule::ATTACKER.is_a(magic_vocabulary::card_text::card_type(
                    cards::CardType::Land,
                ));
                assert!(answers.eval(&is_land, &cast_forest, None));
                assert!(!answers.eval(&is_land, &cast_bears, None));
                let is_creature = TestRule::ATTACKER.is_a(magic_vocabulary::card_text::card_type(
                    cards::CardType::Creature,
                ));
                assert!(!answers.eval(&is_creature, &cast_forest, None));
                assert!(answers.eval(&is_creature, &cast_bears, None));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn of_player_evaluates_on_the_player() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let attack = TestRule {
            attacker: *bears,
            player: p1.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let on_player = rules::Condition::True.of(TestRule::PLAYER);
                assert!(answers.eval(&on_player, &attack, None));
                let missing = rules::Condition::True.of(rules::ArgId("missing"));
                assert!(!answers.eval(&missing, &attack, None));
                assert!(answers.eval(
                    &rules::life().of(TestRule::PLAYER).is(rules::Value(20).or_more()),
                    &attack,
                    None
                ));
                assert!(!answers.eval(
                    &rules::life().of(TestRule::PLAYER).is(rules::Value(21).or_more()),
                    &attack,
                    None
                ));
                assert!(
                    answers.eval(
                        &rules::counters(counters::POISON)
                            .of(TestRule::PLAYER)
                            .is(rules::Value(0).or_less()),
                        &attack,
                        None,
                    )
                );
                assert!(answers.eval(
                    &rules::cards_in_hand().of(TestRule::PLAYER).is(rules::Value(0).or_more()),
                    &attack,
                    None,
                ));
                assert!(!answers.eval(
                    &rules::cards_in_hand().of(TestRule::PLAYER).is(rules::Value(1000).or_more()),
                    &attack,
                    None,
                ));
            })
            .unwrap();
        let context = events::AbilityContext {
            spell_or_ability: *bears,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(answers.eval(
                    &rules::life().is(rules::Value(20).or_more()).of(rules::Players::Opponents),
                    &context,
                    None,
                ));
                assert!(!answers.eval(
                    &rules::life().is(rules::Value(21).or_more()).of(rules::Players::Opponents),
                    &context,
                    None,
                ));
                assert!(
                    answers.eval(
                        &rules::life()
                            .is(rules::Value(20).or_less())
                            .of(rules::an(rules::Players::All)),
                        &context,
                        None,
                    )
                );
                assert!(
                    !answers.eval(
                        &rules::life()
                            .is(rules::Value(19).or_less())
                            .of(rules::an(rules::Players::Opponents)),
                        &context,
                        None,
                    )
                );
                assert!(answers.eval(
                    &rules::life().is(rules::Value(20).or_more()).of(rules::Players::You),
                    &context,
                    None,
                ));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn in_zone_matches_zone_and_owner() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2.hand([GRIZZLY_BEARS])]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let own = TestRule {
            attacker: *bears,
            player: p1.id,
        };
        let foreign = TestRule {
            attacker: *bears,
            player: p2.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let on_own_battlefield =
                    rules::Condition::InZone(zones::ZoneName::Battlefield, TestRule::PLAYER.into())
                        .of(TestRule::ATTACKER);
                assert!(answers.eval(&on_own_battlefield, &own, None));
                assert!(!answers.eval(&on_own_battlefield, &foreign, None));
                let in_own_hand = rules::in_zone(HAND.of(TestRule::PLAYER)).of(TestRule::ATTACKER);
                assert!(!answers.eval(&in_own_hand, &own, None));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn step_is_matches_the_current_step() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::builder()
            .turn(2, turns::Step::Upkeep)
            .players([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let attack = TestRule {
            attacker: *bears,
            player: p1.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(answers.eval(&rules::step_is(turns::Step::Upkeep), &attack, None,));
                assert!(!answers.eval(&rules::step_is(turns::Step::PrecombatMain), &attack, None,));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn main_phase_holds_during_either_main_phase() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let attack = TestRule {
            attacker: *bears,
            player: p1.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(answers.eval(&rules::main_phase(), &attack, None));
            })
            .unwrap();
        let (mut upkeep, [q1, _q2]) = MockGame::builder()
            .turn(2, turns::Step::Upkeep)
            .players([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [resting] = upkeep.player(q1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let upkeep_attack = TestRule {
            attacker: *resting,
            player: q1.id,
        };
        upkeep
            .app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(!answers.eval(&rules::main_phase(), &upkeep_attack, None));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn stack_empty_holds_when_nothing_is_on_the_stack() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let attack = TestRule {
            attacker: *bears,
            player: p1.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(answers.eval(&rules::stack_empty(), &attack, None));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn stack_empty_fails_while_a_spell_is_on_the_stack() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.cast(bolt).targeting(p2)])?;
        let [stacked] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        let cast = TestRule {
            attacker: *stacked,
            player: p1.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(!answers.eval(&rules::stack_empty(), &cast, None));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn active_player_matches_the_turns_active_player() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let own = TestRule {
            attacker: *bears,
            player: p1.id,
        };
        let foreign = TestRule {
            attacker: *bears,
            player: p2.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let active = rules::active_player(TestRule::PLAYER);
                assert!(answers.eval(&active, &own, None));
                assert!(!answers.eval(&active, &foreign, None));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn has_priority_matches_the_priority_player() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.app.update();
        let own = TestRule {
            attacker: *bears,
            player: p1.id,
        };
        let foreign = TestRule {
            attacker: *bears,
            player: p2.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let priority = rules::has_priority(TestRule::PLAYER);
                assert!(answers.eval(&priority, &own, None));
                assert!(!answers.eval(&priority, &foreign, None));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn card_matches_a_card_in_any_zone_but_never_a_token() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([RAISE_THE_ALARM, GRIZZLY_BEARS]).mana_pool(mana![1, W]),
            P2,
        ]);
        let [alarm] = game.player(p1).cards_in(HAND).exactly::<1>(RAISE_THE_ALARM)?;
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(alarm).pass_priority(), p2.pass_priority()])?;
        let [soldier, _] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(SOLDIER_TOKEN)?;
        let [alarm] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RAISE_THE_ALARM)?;
        let context = events::AbilityContext {
            spell_or_ability: *bears,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(answers.eval(&effects::card(), &context, Some(*bears)));
                assert!(answers.eval(&effects::card(), &context, Some(*alarm)));
                assert!(!answers.eval(&effects::card(), &context, Some(*soldier)));
                assert!(!answers.eval(&effects::card(), &context, None));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn operators_flatten_nested_combinators() {
        let tapped = rules::has::<cards::Tapped>();
        let flying = rules::has_keyword(keywords::flying().id);
        let reach = rules::has_keyword(keywords::reach().id);
        let anded = tapped.clone() & flying.clone() & reach.clone();
        assert_eq!(
            anded,
            rules::Condition::All(vec![tapped.clone(), flying.clone(), reach.clone()])
        );
        let ored = tapped.clone() | flying.clone() | reach.clone();
        assert_eq!(
            ored,
            rules::Condition::Any(vec![tapped.clone(), flying, reach.clone()])
        );
        let negated = !tapped.clone();
        assert_eq!(negated, rules::Condition::Not(Box::new(tapped.clone())));
        assert_eq!(
            tapped.clone() & rules::Condition::True,
            rules::Condition::All(vec![tapped, rules::Condition::True])
        );
        assert_eq!(reach, rules::has_keyword(keywords::reach().id));
    }
}
