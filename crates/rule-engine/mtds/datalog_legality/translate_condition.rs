use crate::cards;
use crate::events;
use crate::rules;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;

use crate::legality;

pub fn translate_condition(
    condition: &rules::Condition,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    subject: &'static str,
) -> Result<Vec<Literal>, legality::TranslationError> {
    let is_holder = |reference: &rules::ArgRef| *reference == *holder;
    #[rustfmt::skip]
    let positive = |relation: frogmyr::Rel, terms: Vec<Term>| vec![Literal::Pos(Atom { rel: relation, terms })];
    #[rustfmt::skip]
    let player_fact = |relation: frogmyr::Rel| positive(relation, vec![Term::Var(legality::DatalogLegality::PLAYER_VAR)]);
    if let Some(literals) =
        legality::DatalogLegality::translate_subject_condition(condition, Some(*holder), subject)?
    {
        return Ok(literals);
    }
    if *condition == rules::main_phase() {
        return Ok([
            positive(legality::DatalogLegality::STEP, vec![Term::Var("S")]),
            positive(legality::DatalogLegality::MAIN_STEP, vec![Term::Var("S")]),
        ]
        .concat());
    }
    if *condition == rules::stack_empty() {
        return Ok(player_fact(legality::DatalogLegality::STACK_EMPTY));
    }
    let in_zone = |zone: vocabulary::terms::ZoneName| {
        positive(
            legality::DatalogLegality::IN_ZONE,
            vec![
                Term::Var(subject),
                Term::Val(Value::Sym(legality::DatalogLegality::zone_name(zone))),
                Term::Var(legality::DatalogLegality::PLAYER_VAR),
            ],
        )
    };
    match condition {
        rules::Condition::HasPriority(reference) if is_holder(reference) => {
            Ok(player_fact(legality::DatalogLegality::PRIORITY))
        }
        rules::Condition::ActivePlayer(reference) if is_holder(reference) => {
            Ok(player_fact(legality::DatalogLegality::ACTIVE))
        }
        rules::Condition::ActivePlayer(rules::ArgRef::ControllerOf(id))
            if rules::ArgRef::Arg(*id) == *card =>
        {
            legality::DatalogLegality::translate_active_player_of_controller(condition, subject)
        }
        rules::Condition::ActivePlayer(rules::ArgRef::OwnerOf(id))
            if rules::ArgRef::Arg(*id) == *card
                || *id == events::AbilityContext::SPELL_OR_ABILITY =>
        {
            legality::DatalogLegality::translate_active_player_of_owner(condition, subject)
        }
        rules::Condition::LandPlayAvailable(reference) if is_holder(reference) => {
            Ok(player_fact(legality::DatalogLegality::LAND_PLAY_AVAILABLE))
        }
        rules::Condition::Of(entity, inner) if *entity == *card => {
            translate_condition(inner, card, holder, legality::DatalogLegality::CARD_VAR)
                .map_err(|_| legality::TranslationError::Untranslatable(condition.clone()))
        }
        rules::Condition::Of(entity, inner) if *entity == *holder => {
            translate_condition(inner, card, holder, legality::DatalogLegality::PLAYER_VAR)
                .map_err(|_| legality::TranslationError::Untranslatable(condition.clone()))
        }
        rules::Condition::Of(rules::ArgRef::ControllerOf(id), inner) => {
            legality::DatalogLegality::translate_controller_subject(
                condition, card, holder, id, inner,
            )
        }
        rules::Condition::True => Ok(Vec::new()),
        rules::Condition::ArgAmount(..) => {
            legality::DatalogLegality::translate_arg_amount(condition)
        }
        rules::Condition::InZone(zone, zone_holder)
            if is_holder(zone_holder) || *zone_holder == rules::YOU =>
        {
            Ok(in_zone(*zone))
        }
        rules::Condition::InZoneOf(zone, rules::Players::You) => Ok(in_zone(*zone)),
        rules::Condition::ZoneIs(zone) if subject == legality::DatalogLegality::PLAYER_VAR => {
            Ok(legality::DatalogLegality::translate_zone_is(*zone))
        }
        rules::Condition::PointsTo(component, owner)
            if *component == rules::ComponentRef::relation::<cards::Owner>()
                && is_holder(owner) =>
        {
            Ok(legality::DatalogLegality::translate_owner_points_to(
                subject,
            ))
        }
        rules::Condition::Is(rules::ArgRef::ControllerOf(id))
            if rules::ArgRef::Arg(*id) == *holder =>
        {
            Ok(legality::DatalogLegality::translate_controller_of_holder(
                subject,
            ))
        }
        rules::Condition::StepIs(step) => Ok(legality::DatalogLegality::step_literal(*step)),
        #[rustfmt::skip]
        rules::Condition::ActivationIsManaAbility(_) | rules::Condition::ActivationTiming(_, _) | rules::Condition::ActivationPermanentKind(_, _) | rules::Condition::ActivationLimitIs(_, _) | rules::Condition::ActivationWasUsed(_, _) | rules::Condition::ControllerIs(_) => legality::DatalogLegality::translate_activation_condition(condition, holder),
        _ => Err(legality::TranslationError::Untranslatable(
            condition.clone(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::cards;
    use crate::events;
    use crate::legality;
    use crate::rules;
    use crate::turns;
    use crate::zones;
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;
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
                legality::DatalogLegality::CARD_VAR
            ),
            Ok(vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::PRIORITY,
                terms: vec![Term::Var(legality::DatalogLegality::PLAYER_VAR)],
            })])
        );
        assert_eq!(
            translate_condition(
                &rules::stack_empty(),
                &card,
                &holder,
                legality::DatalogLegality::CARD_VAR
            ),
            Ok(vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::STACK_EMPTY,
                terms: vec![Term::Var(legality::DatalogLegality::PLAYER_VAR)],
            })])
        );
        assert_eq!(
            translate_condition(
                &rules::main_phase(),
                &card,
                &holder,
                legality::DatalogLegality::CARD_VAR
            ),
            Ok(vec![
                Literal::Pos(Atom {
                    rel: legality::DatalogLegality::STEP,
                    terms: vec![Term::Var("S")],
                }),
                Literal::Pos(Atom {
                    rel: legality::DatalogLegality::MAIN_STEP,
                    terms: vec![Term::Var("S")],
                }),
            ])
        );
        let always = rules::Condition::True;
        assert_eq!(
            translate_condition(&always, &card, &holder, legality::DatalogLegality::CARD_VAR),
            Ok(Vec::new())
        );
        let controlled = rules::Condition::True.of(events::Play::CARD.controller());
        assert_eq!(
            translate_condition(
                &controlled,
                &card,
                &holder,
                legality::DatalogLegality::CARD_VAR
            ),
            Ok(vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::CONTROLLER,
                terms: vec![
                    Term::Var(legality::DatalogLegality::CARD_VAR),
                    Term::Var(legality::DatalogLegality::CONTROLLER_VAR),
                ],
            })])
        );
    }

    #[test]
    fn owned_zone_conditions_translate_or_are_unsupported() {
        let card = rules::ArgRef::Arg(events::Play::CARD);
        let holder = rules::ArgRef::Arg(events::Play::PLAYER);
        let expected = Ok(vec![Literal::Pos(Atom {
            rel: legality::DatalogLegality::IN_ZONE,
            terms: vec![
                Term::Var(legality::DatalogLegality::CARD_VAR),
                Term::Val(Value::Sym("Graveyard")),
                Term::Var(legality::DatalogLegality::PLAYER_VAR),
            ],
        })]);
        for condition in [
            rules::in_zone(GRAVEYARD.of(events::Play::PLAYER)),
            rules::in_zone(GRAVEYARD.of(rules::YOU)),
            rules::Condition::InZoneOf(zones::ZoneName::Graveyard, rules::Players::You),
        ] {
            assert_eq!(
                translate_condition(
                    &condition,
                    &card,
                    &holder,
                    legality::DatalogLegality::CARD_VAR
                ),
                expected
            );
        }
        let in_zone_of_all =
            rules::Condition::InZoneOf(zones::ZoneName::Graveyard, rules::Players::All);
        assert_eq!(
            translate_condition(
                &in_zone_of_all,
                &card,
                &holder,
                legality::DatalogLegality::CARD_VAR
            ),
            Err(legality::TranslationError::Untranslatable(in_zone_of_all))
        );
        let zone_of_holder =
            rules::Condition::ZoneIs(zones::ZoneName::Battlefield).of(events::MoveToZone::TO);
        assert_eq!(
            translate_condition(
                &zone_of_holder,
                &rules::ArgRef::Arg(events::MoveToZone::OBJECT),
                &rules::ArgRef::Arg(events::MoveToZone::TO),
                legality::DatalogLegality::CARD_VAR
            ),
            Ok(vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::ZONE_NAME,
                terms: vec![
                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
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
                legality::DatalogLegality::CARD_VAR
            ),
            Err(legality::TranslationError::Untranslatable(zone_of_object))
        );
    }

    #[test]
    fn card_types_other_than_land_translate() {
        let card = rules::ArgRef::Arg(events::Play::CARD);
        let holder = rules::ArgRef::Arg(events::Play::PLAYER);
        assert_eq!(
            translate_condition(
                &rules::card_type(cards::CardType::Instant).of(events::Play::CARD),
                &card,
                &holder,
                legality::DatalogLegality::CARD_VAR
            ),
            Ok(vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::CARD_TYPE,
                terms: vec![
                    Term::Var(legality::DatalogLegality::CARD_VAR),
                    Term::Val(Value::Sym("Instant")),
                ],
            })])
        );
        for (condition, relation, name) in [
            (rules::subtype(cards::FOREST), "subtype", *cards::FOREST),
            (
                rules::supertype(cards::Supertype::Legendary),
                "supertype",
                "Legendary",
            ),
        ] {
            assert_eq!(
                translate_condition(
                    &condition.of(events::Play::CARD),
                    &card,
                    &holder,
                    legality::DatalogLegality::CARD_VAR
                ),
                Ok(vec![Literal::Pos(Atom {
                    rel: frogmyr::Rel(relation),
                    terms: vec![
                        Term::Var(legality::DatalogLegality::CARD_VAR),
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
            translate_condition(
                &attacking,
                &card,
                &holder,
                legality::DatalogLegality::CARD_VAR
            ),
            Ok(vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::HAS,
                terms: vec![
                    Term::Var(legality::DatalogLegality::CARD_VAR),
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
                legality::DatalogLegality::CARD_VAR
            ),
            Ok(vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::STEP,
                terms: vec![Term::Val(Value::Sym("Upkeep"))],
            })]),
            "CR 702.57b: forecast checks the current step"
        );
        let blocked = rules::has::<cards::Blocked>().of(events::Play::CARD);
        assert_eq!(
            translate_condition(
                &blocked,
                &card,
                &holder,
                legality::DatalogLegality::CARD_VAR
            ),
            Err(legality::TranslationError::Untranslatable(blocked.clone()))
        );
    }

    #[test]
    fn compounds_are_not_atoms() {
        let card = rules::ArgRef::Arg(events::Play::CARD);
        let holder = rules::ArgRef::Arg(events::Play::PLAYER);
        let both =
            rules::has_priority(events::Play::PLAYER) & rules::active_player(events::Play::PLAYER);
        assert_eq!(
            translate_condition(&both, &card, &holder, legality::DatalogLegality::CARD_VAR),
            Err(legality::TranslationError::Untranslatable(both.clone()))
        );
        let either =
            rules::has_priority(events::Play::PLAYER) | rules::active_player(events::Play::PLAYER);
        assert_eq!(
            translate_condition(&either, &card, &holder, legality::DatalogLegality::CARD_VAR),
            Err(legality::TranslationError::Untranslatable(either.clone()))
        );
        let negated = !rules::has_priority(events::Play::PLAYER);
        assert_eq!(
            translate_condition(
                &negated,
                &card,
                &holder,
                legality::DatalogLegality::CARD_VAR
            ),
            Err(legality::TranslationError::Untranslatable(negated.clone()))
        );
    }

    #[test]
    fn other_arg_refs_do_not_match() {
        let card = rules::ArgRef::Arg(events::Play::CARD);
        let holder = rules::ArgRef::Arg(events::Play::PLAYER);
        let foreign = rules::has_priority(rules::ArgId("other"));
        assert_eq!(
            translate_condition(
                &foreign,
                &card,
                &holder,
                legality::DatalogLegality::CARD_VAR
            ),
            Err(legality::TranslationError::Untranslatable(foreign.clone()))
        );
    }

    #[test]
    fn of_a_foreign_card_does_not_match() {
        let card = rules::ArgRef::Arg(events::Play::CARD);
        let holder = rules::ArgRef::Arg(events::Play::PLAYER);
        let foreign_card = rules::ArgRef::Arg(rules::ArgId("other"));
        let condition = rules::card_type(cards::CardType::Land).of(foreign_card);
        assert_eq!(
            translate_condition(
                &condition,
                &card,
                &holder,
                legality::DatalogLegality::CARD_VAR
            ),
            Err(legality::TranslationError::Untranslatable(
                condition.clone()
            ))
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
                legality::DatalogLegality::CARD_VAR
            ),
            Ok(vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::CONTROLLER,
                terms: vec![
                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
                    Term::Var(legality::DatalogLegality::CARD_VAR),
                ],
            })])
        );
        let pointing_holder = rules::is(holder);
        assert_eq!(
            translate_condition(
                &pointing_holder,
                &card,
                &holder,
                legality::DatalogLegality::CARD_VAR
            ),
            Err(legality::TranslationError::Untranslatable(
                pointing_holder.clone()
            ))
        );
        let pointing = rules::points_to::<cards::Controller>(controller);
        assert_eq!(
            translate_condition(
                &pointing,
                &card,
                &holder,
                legality::DatalogLegality::CARD_VAR
            ),
            Ok(vec![
                Literal::Pos(Atom {
                    rel: legality::DatalogLegality::CONTROLLER,
                    terms: vec![
                        Term::Var(legality::DatalogLegality::CARD_VAR),
                        Term::Var("W"),
                    ],
                }),
                Literal::Pos(Atom {
                    rel: legality::DatalogLegality::CONTROLLER,
                    terms: vec![
                        Term::Var(legality::DatalogLegality::PLAYER_VAR),
                        Term::Var("W"),
                    ],
                }),
            ])
        );
        let pointing_holder = rules::points_to::<cards::Controller>(holder);
        assert_eq!(
            translate_condition(
                &pointing_holder,
                &card,
                &holder,
                legality::DatalogLegality::CARD_VAR
            ),
            Err(legality::TranslationError::Untranslatable(
                pointing_holder.clone()
            ))
        );
        let foreign = rules::is(rules::ArgRef::Arg(rules::ArgId("other")));
        assert_eq!(
            translate_condition(
                &foreign,
                &card,
                &holder,
                legality::DatalogLegality::CARD_VAR
            ),
            Err(legality::TranslationError::Untranslatable(foreign.clone()))
        );
    }

    #[test]
    fn arg_amount_reads_the_per_query_event_arg_fact() {
        let card = rules::ArgRef::Arg(events::Activate::PERMANENT);
        let holder = rules::ArgRef::Arg(events::Activate::PLAYER);
        let amount = events::Activate::PERMANENT_SYMBOLS.is_amount(rules::greater_than(0));
        assert_eq!(
            translate_condition(&amount, &card, &holder, legality::DatalogLegality::CARD_VAR),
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
        let subject = legality::DatalogLegality::CARD_VAR;
        let entity = Term::Var(subject);
        let ability = Term::Var(legality::DatalogLegality::ABILITY_VAR);
        let activation = |rel: frogmyr::Rel, extra: Vec<Term>| {
            let mut terms = vec![entity, ability];
            terms.extend(extra);
            vec![Literal::Pos(Atom { rel, terms })]
        };
        let did_activate = vec![Literal::Pos(Atom {
            rel: legality::DatalogLegality::DID_ACTIVATE,
            terms: vec![
                Term::Var("T"),
                Term::Var("S"),
                entity,
                Term::Var("AP"),
                ability,
            ],
        })];
        let this_turn = Literal::Pos(Atom {
            rel: legality::DatalogLegality::TURN_NUMBER,
            terms: vec![Term::Var("T")],
        });
        let cases = [
            (
                rules::Condition::ActivationIsManaAbility(events::Activate::ABILITY),
                activation(
                    legality::DatalogLegality::ACTIVATION_IS_MANA_ABILITY,
                    vec![],
                ),
            ),
            (
                rules::Condition::ActivationTiming(events::Activate::ABILITY, Timing::Sorcery),
                activation(
                    legality::DatalogLegality::ACTIVATION_TIMING,
                    vec![Term::Val(Value::Sym("Sorcery"))],
                ),
            ),
            (
                rules::Condition::ActivationPermanentKind(
                    events::Activate::ABILITY,
                    PermanentActivation::Untap,
                ),
                activation(
                    legality::DatalogLegality::ACTIVATION_PERMANENT_KIND,
                    vec![Term::Val(Value::Sym("untap"))],
                ),
            ),
            (
                rules::Condition::ActivationLimitIs(
                    events::Activate::ABILITY,
                    ActivationLimit::Once,
                ),
                activation(
                    legality::DatalogLegality::ACTIVATION_LIMIT,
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
                    rel: legality::DatalogLegality::CONTROLLER,
                    terms: vec![entity, Term::Var(legality::DatalogLegality::PLAYER_VAR)],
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
}
