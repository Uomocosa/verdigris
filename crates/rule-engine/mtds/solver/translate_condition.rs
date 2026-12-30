use crate::cards;
use crate::events;
use crate::rules;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;

use crate::datalog;

pub fn translate_condition(
    condition: &rules::Condition,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    subject: &'static str,
) -> Result<Vec<Literal>, datalog::TranslationError> {
    let is_holder = |reference: &rules::ArgRef| *reference == *holder;
    #[rustfmt::skip]
    let positive = |relation: frogmyr::Rel, terms: Vec<Term>| vec![Literal::Pos(Atom { rel: relation, terms })];
    #[rustfmt::skip]
    let player_fact = |relation: frogmyr::Rel| positive(relation, vec![Term::Var(datalog::Solver::Y_VAR)]);
    if let Some(literals) =
        datalog::Solver::translate_subject_condition(condition, Some(*holder), subject)?
    {
        return Ok(literals);
    }
    if *condition == rules::main_phase() {
        return Ok([
            positive(datalog::Solver::STEP, vec![Term::Var("S")]),
            positive(datalog::Solver::MAIN_STEP, vec![Term::Var("S")]),
        ]
        .concat());
    }
    if *condition == rules::stack_empty() {
        return Ok(player_fact(datalog::Solver::STACK_EMPTY));
    }
    let in_zone =
        |zone: vocabulary::terms::ZoneName| datalog::Solver::in_zone_literals(zone, subject);
    match condition {
        rules::Condition::HasPriority(reference) if is_holder(reference) => {
            Ok(player_fact(datalog::Solver::PRIORITY))
        }
        rules::Condition::ActivePlayer(reference) if is_holder(reference) => {
            Ok(player_fact(datalog::Solver::ACTIVE))
        }
        rules::Condition::ActivePlayer(rules::ArgRef::ControllerOf(id))
            if rules::ArgRef::Arg(*id) == *card =>
        {
            datalog::Solver::translate_active_player_of_controller(condition, subject)
        }
        rules::Condition::ActivePlayer(rules::ArgRef::OwnerOf(id))
            if rules::ArgRef::Arg(*id) == *card
                || *id == events::AbilityContext::SPELL_OR_ABILITY =>
        {
            datalog::Solver::translate_active_player_of_owner(condition, subject)
        }
        rules::Condition::LandPlayAvailable(reference) if is_holder(reference) => {
            Ok(player_fact(datalog::Solver::LAND_PLAY_AVAILABLE))
        }
        rules::Condition::Of(entity, inner) if *entity == *card => {
            translate_condition(inner, card, holder, datalog::Solver::X_VAR)
                .map_err(|_| datalog::TranslationError::Untranslatable(condition.clone()))
        }
        rules::Condition::Of(entity, inner) if *entity == *holder => {
            translate_condition(inner, card, holder, datalog::Solver::Y_VAR)
                .map_err(|_| datalog::TranslationError::Untranslatable(condition.clone()))
        }
        rules::Condition::Of(rules::ArgRef::ControllerOf(id), inner) => {
            datalog::Solver::translate_controller_subject(condition, card, holder, id, inner)
        }
        rules::Condition::True => Ok(Vec::new()),
        rules::Condition::ArgAmount(..) => datalog::Solver::translate_arg_amount(condition),
        rules::Condition::InZone(zone, zone_holder)
            if is_holder(zone_holder) || *zone_holder == rules::ArgRef::from(rules::YOU) =>
        {
            Ok(in_zone(*zone))
        }
        rules::Condition::InZoneOf(zone, rules::Players::You) => Ok(in_zone(*zone)),
        rules::Condition::ZoneIs(zone) if subject == datalog::Solver::Y_VAR => {
            Ok(datalog::Solver::translate_zone_is(*zone))
        }
        rules::Condition::PointsTo(component, owner)
            if *component == rules::ComponentRef::relation::<cards::Owner>()
                && is_holder(owner) =>
        {
            Ok(datalog::Solver::translate_owner_points_to(subject))
        }
        rules::Condition::Is(rules::ArgRef::ControllerOf(id))
            if rules::ArgRef::Arg(*id) == *holder =>
        {
            Ok(datalog::Solver::translate_controller_of_holder(subject))
        }
        rules::Condition::StepIs(step) => Ok(datalog::Solver::step_literal(*step)),
        #[rustfmt::skip]
        rules::Condition::ActivationIsManaAbility(_) | rules::Condition::ActivationTiming(_, _) | rules::Condition::ActivationPermanentKind(_, _) | rules::Condition::ActivationLimitIs(_, _) | rules::Condition::ActivationWasUsed(_, _) | rules::Condition::ControllerIs(_) => datalog::Solver::translate_activation_condition(condition, holder),
        _ => Err(datalog::TranslationError::Untranslatable(condition.clone())),
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::cards;
    use crate::datalog;
    use crate::events;
    use crate::keywords;
    use crate::mana;
    use crate::rules;
    use crate::testing::ConditionRow;
    use crate::testing::ELECTROS_BOLT;
    use crate::testing::EventKind;
    use crate::testing::FAITHLESS_SALVAGING;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::LIGHTNING_BOLT;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::SnapshotA;
    use crate::testing::SnapshotAPrime;
    use crate::testing::SnapshotB;
    use crate::testing::SnapshotCombat;
    use crate::testing::THINK_TWICE;
    use crate::testing::TOPAN_FREEBLADE;
    use crate::testing::TestPlayerActions;
    use crate::testing::TestResult;
    use crate::testing::datalog_derived;
    use crate::testing::sample;
    use crate::testing::snapshot_a;
    use crate::testing::snapshot_a_prime;
    use crate::testing::snapshot_b;
    use crate::testing::snapshot_combat;
    use crate::turns;
    use crate::zones;
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;
    use std::collections::HashMap;
    use vocabulary::terms::{ActivationLimit, PermanentActivation, Timing, Window};

    use super::translate_condition;

    #[test]
    fn test_usage() {
        let card = rules::ArgRef::Arg(events::Play::CARD);
        let holder = rules::ArgRef::Arg(events::Play::PLAYER);
        assert_eq!(
            translate_condition(
                &rules::has_priority(events::Play::PLAYER),
                &card,
                &holder,
                datalog::Solver::X_VAR
            ),
            Ok(vec![Literal::Pos(Atom {
                rel: datalog::Solver::PRIORITY,
                terms: vec![Term::Var(datalog::Solver::Y_VAR)],
            })])
        );
        assert_eq!(
            translate_condition(
                &rules::stack_empty(),
                &card,
                &holder,
                datalog::Solver::X_VAR
            ),
            Ok(vec![Literal::Pos(Atom {
                rel: datalog::Solver::STACK_EMPTY,
                terms: vec![Term::Var(datalog::Solver::Y_VAR)],
            })])
        );
        assert_eq!(
            translate_condition(&rules::main_phase(), &card, &holder, datalog::Solver::X_VAR),
            Ok(vec![
                Literal::Pos(Atom {
                    rel: datalog::Solver::STEP,
                    terms: vec![Term::Var("S")],
                }),
                Literal::Pos(Atom {
                    rel: datalog::Solver::MAIN_STEP,
                    terms: vec![Term::Var("S")],
                }),
            ])
        );
        let always = rules::Condition::True;
        assert_eq!(
            translate_condition(&always, &card, &holder, datalog::Solver::X_VAR),
            Ok(Vec::new())
        );
        let controlled = rules::Condition::True.of(events::Play::CARD.controller());
        assert_eq!(
            translate_condition(&controlled, &card, &holder, datalog::Solver::X_VAR),
            Ok(vec![Literal::Pos(Atom {
                rel: datalog::Solver::CONTROLLER,
                terms: vec![
                    Term::Var(datalog::Solver::X_VAR),
                    Term::Var(datalog::Solver::CONTROLLER_VAR),
                ],
            })])
        );
    }

    #[test]
    fn owned_zone_conditions_translate_or_are_unsupported() {
        let card = rules::ArgRef::Arg(events::Play::CARD);
        let holder = rules::ArgRef::Arg(events::Play::PLAYER);
        let expected = Ok(vec![Literal::Pos(Atom {
            rel: datalog::Solver::IN_ZONE,
            terms: vec![
                Term::Var(datalog::Solver::X_VAR),
                Term::Val(Value::Sym("Graveyard")),
                Term::Var(datalog::Solver::Y_VAR),
            ],
        })]);
        for condition in [
            rules::in_zone(GRAVEYARD.of(events::Play::PLAYER)).into(),
            rules::in_zone(GRAVEYARD.of(rules::YOU)).into(),
            rules::Condition::InZoneOf(zones::ZoneName::Graveyard, rules::Players::You),
        ] {
            assert_eq!(
                translate_condition(&condition, &card, &holder, datalog::Solver::X_VAR),
                expected
            );
        }
        let in_zone_of_all =
            rules::Condition::InZoneOf(zones::ZoneName::Graveyard, rules::Players::All);
        assert_eq!(
            translate_condition(&in_zone_of_all, &card, &holder, datalog::Solver::X_VAR),
            Err(datalog::TranslationError::Untranslatable(in_zone_of_all))
        );
        let zone_of_holder =
            rules::Condition::ZoneIs(zones::ZoneName::Battlefield).of(events::MoveToZone::TO);
        assert_eq!(
            translate_condition(
                &zone_of_holder,
                &rules::ArgRef::Arg(events::MoveToZone::OBJECT),
                &rules::ArgRef::Arg(events::MoveToZone::TO),
                datalog::Solver::X_VAR
            ),
            Ok(vec![Literal::Pos(Atom {
                rel: datalog::Solver::ZONE_NAME,
                terms: vec![
                    Term::Var(datalog::Solver::Y_VAR),
                    Term::Val(Value::Sym("Battlefield")),
                ],
            })])
        );
        let zone_of_object =
            rules::Condition::ZoneIs(zones::ZoneName::Battlefield).of(events::MoveToZone::OBJECT);
        assert_eq!(
            translate_condition(
                &zone_of_object,
                &rules::ArgRef::Arg(events::MoveToZone::OBJECT),
                &rules::ArgRef::Arg(events::MoveToZone::TO),
                datalog::Solver::X_VAR
            ),
            Err(datalog::TranslationError::Untranslatable(zone_of_object))
        );
    }

    #[test]
    fn card_types_other_than_land_translate() {
        let card = rules::ArgRef::Arg(events::Play::CARD);
        let holder = rules::ArgRef::Arg(events::Play::PLAYER);
        assert_eq!(
            translate_condition(
                &events::Play::CARD
                    .is_a(vocabulary::card_text::card_type(cards::CardType::Instant)),
                &card,
                &holder,
                datalog::Solver::X_VAR
            ),
            Ok(vec![Literal::Pos(Atom {
                rel: datalog::Solver::CONSIDERED_CARD_TYPE,
                terms: vec![
                    Term::Var(datalog::Solver::X_VAR),
                    Term::Val(Value::Sym("Instant")),
                ],
            })])
        );
        for (condition, relation, name) in [
            (
                rules::Condition::from(vocabulary::card_text::subtype(cards::FOREST)),
                "considered_subtype",
                *cards::FOREST,
            ),
            (
                rules::Condition::from(vocabulary::card_text::supertype(
                    cards::Supertype::Legendary,
                )),
                "considered_supertype",
                "Legendary",
            ),
        ] {
            assert_eq!(
                translate_condition(
                    &condition.of(events::Play::CARD),
                    &card,
                    &holder,
                    datalog::Solver::X_VAR
                ),
                Ok(vec![Literal::Pos(Atom {
                    rel: frogmyr::Rel(relation),
                    terms: vec![
                        Term::Var(datalog::Solver::X_VAR),
                        Term::Val(Value::Sym(name)),
                    ],
                })])
            );
        }
    }

    #[test]
    fn an_untranslatable_atom_is_an_explicit_error() {
        let card = rules::ArgRef::Arg(events::Play::CARD);
        let holder = rules::ArgRef::Arg(events::Play::PLAYER);
        let attacking = rules::has::<cards::Attacking>().of(events::Play::CARD);
        assert_eq!(
            translate_condition(&attacking, &card, &holder, datalog::Solver::X_VAR),
            Ok(vec![Literal::Pos(Atom {
                rel: datalog::Solver::HAS,
                terms: vec![
                    Term::Var(datalog::Solver::X_VAR),
                    Term::Val(Value::Sym("attacking")),
                ],
            })]),
            "CR 506.5: an attacking creature is a projected has(attacking) fact"
        );
        assert_eq!(
            translate_condition(
                &rules::step_is(turns::Step::Upkeep),
                &card,
                &holder,
                datalog::Solver::X_VAR
            ),
            Ok(vec![Literal::Pos(Atom {
                rel: datalog::Solver::STEP,
                terms: vec![Term::Val(Value::Sym("Upkeep"))],
            })]),
            "CR 702.57b: forecast checks the current step"
        );
        let bestowed = rules::has::<cards::Bestowed>().of(events::Play::CARD);
        assert_eq!(
            translate_condition(&bestowed, &card, &holder, datalog::Solver::X_VAR),
            Err(datalog::TranslationError::Untranslatable(bestowed.clone()))
        );
    }

    #[test]
    fn compounds_are_not_atoms() {
        let card = rules::ArgRef::Arg(events::Play::CARD);
        let holder = rules::ArgRef::Arg(events::Play::PLAYER);
        let both =
            rules::has_priority(events::Play::PLAYER) & rules::active_player(events::Play::PLAYER);
        assert_eq!(
            translate_condition(&both, &card, &holder, datalog::Solver::X_VAR),
            Err(datalog::TranslationError::Untranslatable(both.clone()))
        );
        let either =
            rules::has_priority(events::Play::PLAYER) | rules::active_player(events::Play::PLAYER);
        assert_eq!(
            translate_condition(&either, &card, &holder, datalog::Solver::X_VAR),
            Err(datalog::TranslationError::Untranslatable(either.clone()))
        );
        let negated = !rules::has_priority(events::Play::PLAYER);
        assert_eq!(
            translate_condition(&negated, &card, &holder, datalog::Solver::X_VAR),
            Err(datalog::TranslationError::Untranslatable(negated.clone()))
        );
    }

    #[test]
    fn other_arg_refs_do_not_match() {
        let card = rules::ArgRef::Arg(events::Play::CARD);
        let holder = rules::ArgRef::Arg(events::Play::PLAYER);
        let foreign = rules::has_priority(rules::ArgId("other"));
        assert_eq!(
            translate_condition(&foreign, &card, &holder, datalog::Solver::X_VAR),
            Err(datalog::TranslationError::Untranslatable(foreign.clone()))
        );
    }

    #[test]
    fn of_a_foreign_card_does_not_match() {
        let card = rules::ArgRef::Arg(events::Play::CARD);
        let holder = rules::ArgRef::Arg(events::Play::PLAYER);
        let foreign_card = rules::ArgRef::Arg(rules::ArgId("other"));
        let condition = vocabulary::card_text::card_type(cards::CardType::Land).of(foreign_card);
        assert_eq!(
            translate_condition(&condition, &card, &holder, datalog::Solver::X_VAR),
            Err(datalog::TranslationError::Untranslatable(condition.clone()))
        );
    }

    #[test]
    fn is_against_the_holder_controller_translates() {
        let card = rules::ArgRef::Arg(events::BecomeTarget::TARGET);
        let holder = rules::ArgRef::Arg(events::BecomeTarget::TARGETED_BY);
        let controller = events::BecomeTarget::TARGETED_BY.controller();
        assert_eq!(
            translate_condition(
                &rules::is(controller),
                &card,
                &holder,
                datalog::Solver::X_VAR
            ),
            Ok(vec![Literal::Pos(Atom {
                rel: datalog::Solver::CONTROLLER,
                terms: vec![
                    Term::Var(datalog::Solver::Y_VAR),
                    Term::Var(datalog::Solver::X_VAR),
                ],
            })])
        );
        let pointing_holder = rules::is(holder);
        assert_eq!(
            translate_condition(&pointing_holder, &card, &holder, datalog::Solver::X_VAR),
            Err(datalog::TranslationError::Untranslatable(
                pointing_holder.clone()
            ))
        );
        let pointing = rules::points_to::<cards::Controller>(controller);
        assert_eq!(
            translate_condition(&pointing, &card, &holder, datalog::Solver::X_VAR),
            Ok(vec![
                Literal::Pos(Atom {
                    rel: datalog::Solver::CONTROLLER,
                    terms: vec![Term::Var(datalog::Solver::X_VAR), Term::Var("W"),],
                }),
                Literal::Pos(Atom {
                    rel: datalog::Solver::CONTROLLER,
                    terms: vec![Term::Var(datalog::Solver::Y_VAR), Term::Var("W"),],
                }),
            ])
        );
        let pointing_holder = rules::points_to::<cards::Controller>(holder);
        assert_eq!(
            translate_condition(&pointing_holder, &card, &holder, datalog::Solver::X_VAR),
            Err(datalog::TranslationError::Untranslatable(
                pointing_holder.clone()
            ))
        );
        let foreign = rules::is(rules::ArgRef::Arg(rules::ArgId("other")));
        assert_eq!(
            translate_condition(&foreign, &card, &holder, datalog::Solver::X_VAR),
            Err(datalog::TranslationError::Untranslatable(foreign.clone()))
        );
    }

    #[test]
    fn arg_amount_reads_the_per_query_event_arg_fact() {
        let card = rules::ArgRef::Arg(events::Activate::PERMANENT);
        let holder = rules::ArgRef::Arg(events::Activate::PLAYER);
        let amount = events::Activate::PERMANENT_SYMBOLS.is_amount(rules::greater_than(0));
        assert_eq!(
            translate_condition(&amount, &card, &holder, datalog::Solver::X_VAR),
            Ok(vec![
                Literal::Pos(Atom {
                    rel: vocabulary::datalog::constants::EVENT_ARG,
                    terms: vec![
                        Term::Val(Value::Sym(*events::Activate::PERMANENT_SYMBOLS)),
                        Term::Var("A"),
                    ],
                }),
                Literal::Cmp(Term::Var("A"), frogmyr::CmpOp::Gt, Term::Val(Value::Int(0))),
            ])
        );
    }

    #[test]
    fn activation_conditions_translate_to_projected_facts() {
        let card = rules::ArgRef::Arg(events::Activate::PERMANENT);
        let holder = rules::ArgRef::Arg(events::Activate::PLAYER);
        let subject = datalog::Solver::X_VAR;
        let entity = Term::Var(subject);
        let ability = Term::Var(datalog::Solver::ABILITY_VAR);
        let activation = |rel: frogmyr::Rel, extra: Vec<Term>| {
            let mut terms = vec![entity, ability];
            terms.extend(extra);
            vec![Literal::Pos(Atom { rel, terms })]
        };
        let did_activate = vec![Literal::Pos(Atom {
            rel: datalog::Solver::DID_ACTIVATE,
            terms: vec![
                Term::Var("T"),
                Term::Var("S"),
                entity,
                Term::Var("AP"),
                ability,
            ],
        })];
        let this_turn = Literal::Pos(Atom {
            rel: datalog::Solver::TURN_NUMBER,
            terms: vec![Term::Var("T")],
        });
        let cases = [
            (
                rules::Condition::ActivationIsManaAbility(events::Activate::ABILITY),
                activation(datalog::Solver::ACTIVATION_IS_MANA_ABILITY, vec![]),
            ),
            (
                rules::Condition::ActivationTiming(events::Activate::ABILITY, Timing::Sorcery),
                activation(
                    datalog::Solver::ACTIVATION_TIMING,
                    vec![Term::Val(Value::Sym("Sorcery"))],
                ),
            ),
            (
                rules::Condition::ActivationPermanentKind(
                    events::Activate::ABILITY,
                    PermanentActivation::Untap,
                ),
                activation(
                    datalog::Solver::ACTIVATION_PERMANENT_KIND,
                    vec![Term::Val(Value::Sym("untap"))],
                ),
            ),
            (
                rules::Condition::ActivationLimitIs(
                    events::Activate::ABILITY,
                    ActivationLimit::Once,
                ),
                activation(
                    datalog::Solver::ACTIVATION_LIMIT,
                    vec![Term::Val(Value::Sym("once"))],
                ),
            ),
            (
                rules::Condition::ActivationWasUsed(events::Activate::ABILITY, Window::ThisTurn),
                [did_activate.clone(), vec![this_turn]].concat(),
            ),
            (
                rules::Condition::ActivationWasUsed(events::Activate::ABILITY, Window::Ever),
                did_activate,
            ),
            (
                rules::Condition::ControllerIs(holder),
                vec![Literal::Pos(Atom {
                    rel: datalog::Solver::CONTROLLER,
                    terms: vec![entity, Term::Var(datalog::Solver::Y_VAR)],
                })],
            ),
        ];
        for (condition, expected) in cases {
            assert_eq!(
                translate_condition(&condition, &card, &holder, subject),
                Ok(expected)
            );
        }
    }

    #[test]
    #[rustfmt::skip]
    fn interpreters_agree_per_condition_kind() -> TestResult {
        let SnapshotA { mut game, bears, elves, azusa, drake, wolf, forest, corpse, feeder, p1, p2 } = snapshot_a()?;
        let rows: Vec<ConditionRow> = vec![
            ("Has", rules::has::<cards::Tapped>(), vec![(drake, p1.id, true), (bears, p1.id, false)]),
            ("HasKeyword", rules::has_keyword(keywords::flying().id), vec![(drake, p1.id, true), (bears, p1.id, false), (elves, p1.id, false)]),
            ("PointsTo", rules::points_to::<cards::Owner>(events::Play::PLAYER), vec![(bears, p1.id, true), (wolf, p1.id, false), (bears, p2.id, false)]),
            ("Is", rules::is(events::Play::PLAYER.controller()), vec![(bears, p1.id, false), (wolf, p1.id, false)]),
            ("CardType", rules::Condition::from(vocabulary::card_text::card_type(cards::CardType::Land)), vec![(forest, p1.id, true), (bears, p1.id, false), (corpse, p1.id, false)]),
            ("Color", rules::Condition::from(vocabulary::card_text::color(cards::Color::Green)), vec![(bears, p1.id, true), (drake, p1.id, false)]),
            ("Subtype", rules::Condition::from(vocabulary::card_text::subtype(vocabulary::FOREST)), vec![(forest, p1.id, true), (bears, p1.id, false)]),
            ("Supertype", rules::Condition::from(vocabulary::card_text::supertype(cards::Supertype::Legendary)), vec![(azusa, p1.id, true), (bears, p1.id, false)]),
            ("Characteristic", rules::power().is(rules::Value(3).or_more()), vec![(wolf, p1.id, true), (bears, p1.id, false)]),
            ("PlayerValue", rules::counters(vocabulary::PLUS_ONE_PLUS_ONE).is(rules::Value(1).or_more()), vec![(feeder, p1.id, true), (bears, p1.id, false)]),
            ("Of", rules::Condition::True.of(events::Play::CARD), vec![(bears, p1.id, true), (drake, p1.id, false)]),
            ("All", rules::Condition::from(vocabulary::card_text::card_type(cards::CardType::Creature)) & rules::has::<cards::Tapped>(), vec![(drake, p1.id, true), (bears, p1.id, false), (forest, p1.id, false)]),
            ("Any", rules::main_phase(), vec![(bears, p1.id, true), (wolf, p2.id, true)]),
            ("Not", !rules::Condition::True, vec![(bears, p1.id, true), (drake, p1.id, false)]),
            ("True", rules::Condition::True, vec![(bears, p1.id, true), (forest, p2.id, true)]),
            ("InZone", rules::in_zone(GRAVEYARD.of(events::Play::PLAYER)).into(), vec![(corpse, p1.id, true), (bears, p1.id, false), (corpse, p2.id, false)]),
            ("StepIs", rules::step_is(turns::Step::PrecombatMain), vec![(bears, p1.id, true), (forest, p2.id, true)]),
            ("StackEmpty", rules::stack_empty(), vec![(bears, p1.id, true), (forest, p1.id, true)]),
            ("ActivePlayer", rules::active_player(events::Play::PLAYER), vec![(bears, p1.id, true), (bears, p2.id, false)]),
            ("HasPriority", rules::has_priority(events::Play::PLAYER), vec![(bears, p2.id, true), (bears, p1.id, false)]),
            ("LandPlayAvailable", rules::land_play_available(events::Play::PLAYER), vec![(forest, p1.id, true), (forest, p2.id, true)]),
            ("CountOf", rules::Condition::CountOf(Box::new(rules::Condition::from(vocabulary::card_text::card_type(cards::CardType::Creature))), rules::Comparison::Exactly(1)), vec![(bears, p1.id, true), (forest, p2.id, true)]),
            ("IsOneOfThesePlayers", rules::Condition::IsOneOfThesePlayers(rules::Players::All).of(events::Play::PLAYER), vec![(bears, p1.id, true), (bears, p2.id, true), (wolf, p2.id, true)]),
        ];
        game.read_rules(|answers, _legal| {
            for (name, template, subjects) in &rows {
                let sampled = sample(template);
                assert_eq!(
                    sampled.event,
                    EventKind::Play,
                    "{name}: the J1 sample for this variant must be a Play condition"
                );
                assert_eq!(
                    sampled.known_gap, None,
                    "{name}: the J1 agree kinds have no known gap"
                );
                for (subject, holder, expected) in subjects {
                    let event = events::Play {
                        card: *subject,
                        player: *holder,
                    };
                    let rust = answers.rules.eval(&sampled.condition, &event, Some(*subject));
                    let (derived, root) = match datalog_derived::<events::Play>(answers,
                        &event,
                        p1.id,
                        &sampled.condition,
                    ) {
                        Ok(found) => found,
                        Err(error) => {
                            panic!("{name}: datalog translation failed: {error:?}")
                        }
                    };
                    let in_datalog = derived.contains(
                        &root.rel,
                        &[
                            Value::Entity(subject.to_bits()),
                            Value::Entity(holder.to_bits()),
                        ],
                    );
                    assert_eq!(
                        rust, in_datalog,
                        "{name}: Rust and Datalog disagree for subject {subject:?} holder {holder:?}"
                    );
                    assert_eq!(
                        rust, *expected,
                        "{name}: unexpected value for subject {subject:?} holder {holder:?}"
                    );
                }
            }
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn in_zone_of_you_on_play() -> TestResult {
        let SnapshotA {
            mut game,
            bears,
            forest,
            wolf,
            p1,
            p2,
            ..
        } = snapshot_a()?;
        let template =
            rules::Condition::InZoneOf(zones::ZoneName::Battlefield, rules::Players::You);
        let sampled = sample(&template);
        game.read_rules(|answers, _legal| {
            for (subject, holder, expected) in [
                (bears, p1.id, true),
                (forest, p1.id, false),
                (wolf, p1.id, false),
                (wolf, p2.id, true),
            ] {
                let event = events::Play {
                    card: subject,
                    player: holder,
                };
                let rust = answers.rules.eval(&sampled.condition, &event, Some(subject));
                let (derived, root) = match datalog_derived::<events::Play>(
                    answers,
                    &event,
                    p1.id,
                    &sampled.condition,
                ) {
                    Ok(found) => found,
                    Err(error) => panic!("InZoneOf: datalog translation failed: {error:?}"),
                };
                let in_datalog = derived.contains(
                    &root.rel,
                    &[
                        Value::Entity(subject.to_bits()),
                        Value::Entity(holder.to_bits()),
                    ],
                );
                assert_eq!(
                    rust, in_datalog,
                    "InZoneOf: Rust and Datalog disagree for subject {subject:?} holder {holder:?}"
                );
                assert_eq!(
                    rust, expected,
                    "InZoneOf: unexpected value for subject {subject:?} holder {holder:?}"
                );
            }
        })
        .unwrap();
        Ok(())
    }

    #[test]
    #[rustfmt::skip]
    fn interpreters_agree_in_upkeep_snapshot() -> TestResult {
        let SnapshotAPrime { mut game, bears, wolf, p1, p2 } = snapshot_a_prime()?;
        let rows: Vec<ConditionRow> = vec![
            ("StepIs", rules::step_is(turns::Step::PrecombatMain), vec![(bears, p1.id, false), (wolf, p2.id, false)]),
            ("Any(main_phase)", rules::main_phase(), vec![(bears, p1.id, false), (wolf, p2.id, false)]),
        ];
        game.read_rules(|answers, _legal| {
            for (name, template, subjects) in &rows {
                let sampled = sample(template);
                assert_eq!(sampled.event, EventKind::Play, "{name}: the sample for this variant must be a Play condition");
                assert_eq!(sampled.known_gap, None, "{name}: this agree kind has no known gap");
                for (subject, holder, expected) in subjects {
                    let event = events::Play { card: *subject, player: *holder };
                    let rust = answers.rules.eval(&sampled.condition, &event, Some(*subject));
                    let (derived, root) = match datalog_derived::<events::Play>(answers, &event, p1.id, &sampled.condition) {
                        Ok(found) => found,
                        Err(error) => panic!("{name}: datalog translation failed: {error:?}"),
                    };
                    let in_datalog = derived.contains(&root.rel, &[Value::Entity(subject.to_bits()), Value::Entity(holder.to_bits())]);
                    assert_eq!(rust, in_datalog, "{name}: Rust and Datalog disagree for subject {subject:?} holder {holder:?}");
                    assert_eq!(rust, *expected, "{name}: unexpected value for subject {subject:?} holder {holder:?}");
                }
            }
        }).unwrap();
        Ok(())
    }

    #[test]
    #[rustfmt::skip]
    fn interpreters_agree_with_bolt_on_the_stack() -> TestResult {
        let SnapshotB { mut game, bolt, bears, p1, p2 } = snapshot_b()?;
        let ever = rules::Condition::Happened(rules::EventPattern::Cast { caster: rules::Players::You }, Window::Ever);
        let this_turn = rules::Condition::Happened(rules::EventPattern::Cast { caster: rules::Players::You }, Window::ThisTurn);
        let rows: Vec<ConditionRow> = vec![
            ("StackEmpty", rules::stack_empty(), vec![(bolt, p1.id, false), (bears, p1.id, false), (bears, p2.id, false)]),
            ("HappenedEver", ever, vec![(bolt, p1.id, true), (bolt, p2.id, false), (bears, p1.id, true)]),
            ("HappenedThisTurn", this_turn, vec![(bolt, p1.id, true), (bolt, p2.id, false)]),
        ];
        game.read_rules(|answers, _legal| {
            for (name, condition, subjects) in &rows {
                let sampled = sample(condition);
                assert_eq!(sampled.event, EventKind::Play, "{name}: the sample for this variant must be a Play condition");
                assert_eq!(sampled.known_gap, None, "{name}: this agree kind has no known gap");
                for (subject, holder, expected) in subjects {
                    let event = events::Play { card: *subject, player: *holder };
                    let rust = answers.rules.eval(condition, &event, Some(*subject));
                    let (derived, root) = match datalog_derived::<events::Play>(answers, &event, p1.id, condition) {
                        Ok(found) => found,
                        Err(error) => panic!("{name}: datalog translation failed: {error:?}"),
                    };
                    let in_datalog = derived.contains(&root.rel, &[Value::Entity(subject.to_bits()), Value::Entity(holder.to_bits())]);
                    assert_eq!(rust, in_datalog, "{name}: Rust and Datalog disagree for subject {subject:?} holder {holder:?}");
                    assert_eq!(rust, *expected, "{name}: unexpected value for subject {subject:?} holder {holder:?}");
                }
            }
        }).unwrap();
        Ok(())
    }

    #[test]
    fn exiled_this_turn_agrees_after_a_graveyard_move() -> TestResult {
        use vocabulary::prelude::*;
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.cast(bolt).targeting(bears)])?;
        game.pass_priority_all()?;
        game.tick();
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        let [moved_bears] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
        let moved = *moved_bears;
        let exiled_this_turn = happened(
            MOVE_TO_ZONE & zone_is(vocabulary::terms::ZoneName::Exile).of(events::MoveToZone::TO),
        )
        .at(events::MoveToZone::OBJECT)
        .this_turn()
        .of(events::Play::CARD);
        let moved_this_turn = happened(MOVE_TO_ZONE)
            .at(events::MoveToZone::OBJECT)
            .this_turn()
            .of(events::Play::CARD);
        game.read_rules(|answers, _legal| {
            let event = events::Play {
                card: moved,
                player: p1.id,
            };
            for (name, condition, expected) in [
                ("moved this turn", &moved_this_turn, true),
                ("exiled this turn", &exiled_this_turn, false),
            ] {
                let rust = answers.rules.eval(condition, &event, Some(moved));
                assert_eq!(rust, expected, "{name}: Rust");
                let (derived, root) =
                    datalog_derived::<events::Play>(answers, &event, p1.id, condition)
                        .unwrap_or_else(|error| {
                            panic!("{name}: datalog translation failed: {error:?}")
                        });
                let in_datalog = derived.contains(
                    &root.rel,
                    &[
                        frogmyr::Value::Entity(moved.to_bits()),
                        frogmyr::Value::Entity(p1.id.to_bits()),
                    ],
                );
                assert_eq!(in_datalog, expected, "{name}: Datalog");
            }
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn discarded_this_turn_agrees_after_the_spell_resolves_to_the_graveyard() -> TestResult {
        use vocabulary::prelude::*;
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([FAITHLESS_SALVAGING, ELECTROS_BOLT, GRIZZLY_BEARS]).mana_pool(mana![2, R, R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [salvaging] = game.player(p1).cards_in(HAND).exactly::<1>(FAITHLESS_SALVAGING)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(ELECTROS_BOLT)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(salvaging).pass_priority(), p2.pass_priority()])?;
        for _ in 0..10 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        game.play([p1.discard([bolt])])?;
        game.tick();
        game.tick();
        let [bolt_in_graveyard] =
            game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ELECTROS_BOLT)?;
        game.play([p1.cast_in_form(
            bolt_in_graveyard,
            vocabulary::terms::CastForm::Alternative(
                vocabulary::terms::KeywordId("702.187a/mayhem"),
                0,
            ),
        )])?;
        game.tick();
        game.tick();
        game.play([
            TestPlayerActions::of(p1).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [bolt_again] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ELECTROS_BOLT)?;
        let again = *bolt_again;
        let discarded_this_turn =
            happened(DISCARD).at(events::Discard::CARDS).this_turn().of(events::Cast::SPELL);
        game.read_rules(|answers, _legal| {
            let event = events::Cast {
                spell: again,
                caster: p1.id,
            };
            assert!(
                !answers.rules.eval(&discarded_this_turn, &event, Some(again)),
                "Rust: 400.7 - the object that came back to the graveyard after resolving was not the discarded card"
            );
            let (derived, root) =
                datalog_derived::<events::Cast>(answers, &event, p1.id, &discarded_this_turn)
                    .unwrap_or_else(|error| panic!("datalog translation failed: {error:?}"));
            assert!(
                !derived.contains(
                    &root.rel,
                    &[
                        frogmyr::Value::Entity(again.to_bits()),
                        frogmyr::Value::Entity(p1.id.to_bits()),
                    ],
                ),
                "Datalog: 400.7 - the object that came back to the graveyard after resolving was not the discarded card"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    #[rustfmt::skip]
    fn each_assigned_holds_when_every_permanent_takes_lethal_damage() -> TestResult {
        let SnapshotCombat { mut game, rats, blocker, bystander, .. } = snapshot_combat()?;
        let condition = sample(&rules::Condition::EachAssigned(Box::new(vocabulary::card_text::permanent()), vocabulary::LETHAL_DAMAGE.named().unwrap())).condition;
        let event = events::AssignCombatDamage { target: blocker, source: rats, amount: 1 };
        game.read_rules(|answers, _legal| {
            let lethal = HashMap::from([(rats, 1), (blocker, 1), (bystander, 1)]);
            assert!(answers.rules.eval_with_proposal(&condition, &event, Some(blocker), Some(&lethal), false), "EachAssigned: 1 damage from Typhoid Rats is lethal to every permanent here");
            let short = HashMap::from([(blocker, 1), (bystander, 1)]);
            assert!(!answers.rules.eval_with_proposal(&condition, &event, Some(blocker), Some(&short), false), "EachAssigned: Typhoid Rats taking no proposed damage is not lethal");
        }).unwrap();
        Ok(())
    }

    #[test]
    #[rustfmt::skip]
    fn paid_alternative_cost_holds_for_flashback_think_twice_on_the_stack() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]).graveyard([THINK_TWICE]).mana_pool(mana![2, U]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        game.play([p1.cast_in_form(think_twice, vocabulary::terms::CastForm::Alternative(vocabulary::terms::KeywordId("702.34a/flashback"), 0))])?;
        let [on_stack] = game.stack().exactly::<1>(THINK_TWICE)?;
        let condition = sample(&rules::Condition::PaidAlternativeCost(vocabulary::terms::KeywordId("702.34a/flashback"), 0)).condition;
        game.read_rules(|answers, _legal| {
            let event = events::Play { card: *on_stack, player: p1.id };
            assert!(answers.rules.eval(&condition, &event, Some(*on_stack)), "PaidAlternativeCost(flashback): Think Twice cast from the graveyard paid flashback");
            assert!(!answers.rules.eval(&condition, &event, Some(*bears)), "PaidAlternativeCost(flashback): Grizzly Bears paid no alternative cost");
            let flashback = vocabulary::terms::KeywordId("702.34a/flashback");
            let was_paid = rules::Condition::PaidAdditionalCost(flashback, 0) | rules::Condition::PaidAlternativeCost(flashback, 0);
            assert!(answers.rules.eval(&was_paid, &event, Some(*on_stack)), "cost_of(flashback).was_paid(): Think Twice cast with flashback has paid it");
            assert!(!answers.rules.eval(&was_paid, &event, Some(*bears)), "cost_of(flashback).was_paid(): Grizzly Bears paid no flashback cost");
        }).unwrap();
        Ok(())
    }

    #[test]
    #[rustfmt::skip]
    fn has_designation_holds_for_renowned_freeblade() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([TOPAN_FREEBLADE, GRIZZLY_BEARS]), P2]);
        let [freeblade] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TOPAN_FREEBLADE)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.pass_to(turns::Step::DeclareAttackers), p2.pass_to(turns::Step::DeclareAttackers), p1.declare_attackers([freeblade])])?;
        game.play([p1.pass_to(turns::Step::CombatDamage), p2.pass_to(turns::Step::CombatDamage), p1.pass_priority(), p2.pass_priority()])?;
        let condition = sample(&rules::Condition::HasDesignation(vocabulary::RENOWNED)).condition;
        game.read_rules(|answers, _legal| {
            assert!(answers.rules.eval(&condition, &events::Play { card: *freeblade, player: p1.id }, Some(*freeblade)), "HasDesignation(RENOWNED): Topan Freeblade became renowned");
            assert!(!answers.rules.eval(&condition, &events::Play { card: *bears, player: p1.id }, Some(*bears)), "HasDesignation(RENOWNED): Grizzly Bears did not become renowned");
        }).unwrap();
        Ok(())
    }
}
