use crate::cards;
use crate::datalog;
use crate::events;
use crate::rules;
use frogmyr::Atom;
use frogmyr::CmpOp;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::terms::ZoneName;

pub fn translate_pick_condition(
    answers: &rules::Rules,
    condition: &rules::Condition,
    context: events::AbilityContext,
) -> Result<Vec<Vec<Literal>>, datalog::TranslationError> {
    let ground = |reference: &rules::ArgRef| match answers.resolve(*reference, &context) {
        Some(rules::ArgValue::Entity(found)) => Some(found),
        Some(rules::ArgValue::ObjectOrPlayer(found)) => Some(found.entity()),
        Some(rules::ArgValue::Player(player)) => Some(*player),
        _ => None,
    };
    let untranslatable = || datalog::TranslationError::Untranslatable(condition.clone());
    let x = Term::Var(datalog::Solver::X_VAR);
    let cmp = |op: CmpOp, entity: bevy::prelude::Entity| {
        let comparison = Literal::Cmp(x, op, Term::Val(Value::Entity(entity.to_bits())));
        vec![vec![comparison]]
    };
    let pos = |rel: frogmyr::Rel, terms: Vec<Term>| Literal::Pos(Atom { rel, terms });
    let in_zone = |zone: ZoneName, holder: bevy::prelude::Entity| {
        vec![vec![pos(
            datalog::Solver::IN_ZONE,
            vec![
                Term::Var(datalog::Solver::X_VAR),
                Term::Val(Value::Sym(datalog::Solver::zone_name(zone))),
                Term::Val(Value::Entity(holder.to_bits())),
            ],
        )]]
    };
    match condition {
        rules::Condition::All(children) => {
            let mut bodies = vec![Vec::new()];
            for child in children {
                let mut grown = Vec::new();
                for prefix in &bodies {
                    let suffixes =
                        datalog::Solver::translate_pick_condition(answers, child, context)?;
                    for suffix in suffixes {
                        grown.push(prefix.iter().chain(&suffix).cloned().collect());
                    }
                }
                bodies = grown;
            }
            Ok(bodies)
        }
        rules::Condition::Any(children) => Ok(children
            .iter()
            .map(|child| datalog::Solver::translate_pick_condition(answers, child, context))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .flatten()
            .collect()),
        rules::Condition::Not(inner) => {
            datalog::Solver::translate_negated_pick_condition(answers, inner, context)
        }
        rules::Condition::Is(reference) => {
            Ok(ground(reference).map_or_default(|entity| cmp(CmpOp::Eq, entity)))
        }
        rules::Condition::InZone(zone, reference) => ground(reference).map_or_else(
            || Err(untranslatable()),
            |holder| Ok(in_zone(*zone, holder)),
        ),
        rules::Condition::InZoneOf(zone, set) => {
            datalog::Solver::translate_pick_in_zone_of(answers, *zone, *set, context)
        }
        rules::Condition::True => Ok(vec![Vec::new()]),
        rules::Condition::Spell => Ok(vec![vec![
            pos(datalog::Solver::ON_STACK, vec![x]),
            pos(
                datalog::Solver::CONSIDERED_CARD_TYPE,
                vec![x, Term::Var("T")],
            ),
        ]]),
        rules::Condition::IsOneOfThesePlayers(set) => {
            datalog::Solver::translate_pick_is_one_of_these_players(answers, *set, context)
        }
        rules::Condition::ControlledBy(set) => {
            datalog::Solver::translate_pick_controlled_by(answers, *set, context)
        }
        rules::Condition::OwnedBy(set) => {
            datalog::Solver::translate_pick_owned_by(answers, *set, context)
        }
        rules::Condition::Characteristic(_, rules::Comparison::Characteristic(..)) => {
            Ok(vec![datalog::Solver::translate_pick_characteristic(
                answers, condition, context,
            )?])
        }
        rules::Condition::Of(reference, inner) => Ok(vec![datalog::Solver::grounded_holder(
            answers, *reference, inner, context,
        )?]),
        rules::Condition::PointsTo(component, reference)
            if *component == rules::ComponentRef::relation::<cards::Controller>() =>
        {
            datalog::Solver::translate_pick_controller_points_to(answers, *reference, context)
        }
        rules::Condition::PointsTo(component, reference)
            if *component == rules::ComponentRef::relation::<cards::Owner>() =>
        {
            datalog::Solver::translate_pick_owner_points_to(answers, *reference, context)
        }
        _ => Ok(vec![
            datalog::Solver::translate_subject_condition(condition, None, "X")?
                .map_or_else(|| Err(untranslatable()), Ok)?,
        ]),
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::cards;
    use crate::datalog;
    use crate::effects;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use crate::zones;
    use bevy::prelude::Entity;
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    use super::translate_pick_condition;

    const SUBJECT: Term = Term::Var(datalog::Solver::X_VAR);

    #[test]
    fn test_usage() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let context = events::AbilityContext {
            spell_or_ability: Entity::PLACEHOLDER,
        };
        let player_context = events::AbilityContext {
            spell_or_ability: *p1,
        };
        game.read_rules(|answers, _| {
            assert_eq!(
                translate_pick_condition(&answers.rules, &effects::creature(), context),
                Ok(vec![vec![
                    Literal::Pos(Atom {
                        rel: datalog::Solver::HAS,
                        terms: vec![
                            SUBJECT,
                            Term::Val(Value::Sym(datalog::Solver::ON_BATTLEFIELD)),
                        ],
                    }),
                    Literal::Pos(Atom {
                        rel: datalog::Solver::CONSIDERED_CARD_TYPE,
                        terms: vec![
                            SUBJECT,
                            Term::Val(Value::Sym(datalog::Solver::card_type_name(
                                cards::CardType::Creature
                            ))),
                        ],
                    }),
                ]])
            );
            assert_eq!(
                translate_pick_condition(
                    &answers.rules,
                    &effects::controlled_by(rules::OPPONENT),
                    player_context
                ),
                Ok(vec![vec![
                    Literal::Pos(Atom {
                        rel: datalog::Solver::CONTROLLER,
                        terms: vec![SUBJECT, Term::Var("W")],
                    }),
                    Literal::Pos(Atom {
                        rel: datalog::Solver::OPPONENT,
                        terms: vec![Term::Val(Value::Entity(p1.id.to_bits())), Term::Var("W"),],
                    }),
                ],])
            );
            assert_eq!(
                translate_pick_condition(&answers.rules, &effects::spell(), context),
                Ok(vec![vec![
                    Literal::Pos(Atom {
                        rel: datalog::Solver::ON_STACK,
                        terms: vec![SUBJECT],
                    }),
                    Literal::Pos(Atom {
                        rel: datalog::Solver::CONSIDERED_CARD_TYPE,
                        terms: vec![SUBJECT, Term::Var("T")],
                    }),
                ]])
            );
            assert_eq!(
                translate_pick_condition(
                    &answers.rules,
                    &effects::in_zone(HAND.of(rules::YOU)),
                    player_context
                ),
                Ok(vec![vec![Literal::Pos(Atom {
                    rel: datalog::Solver::IN_ZONE,
                    terms: vec![
                        SUBJECT,
                        Term::Val(Value::Sym("Hand")),
                        Term::Val(Value::Entity(p1.id.to_bits())),
                    ],
                })]])
            );
            for (filter, name) in [
                (effects::token(), "token"),
                (effects::attacking(), "attacking"),
            ] {
                assert_eq!(
                    translate_pick_condition(&answers.rules, &filter, context),
                    Ok(vec![vec![Literal::Pos(Atom {
                        rel: datalog::Solver::HAS,
                        terms: vec![SUBJECT, Term::Val(Value::Sym(name))],
                    })]])
                );
            }
        })
        .unwrap();
    }

    #[test]
    fn negated_land_filter_translates_as_a_disjunction() {
        let (mut game, [_p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let context = events::AbilityContext {
            spell_or_ability: Entity::PLACEHOLDER,
        };
        game.read_rules(|answers, _| {
            let filter = effects::permanent() & !effects::land();
            let translated = translate_pick_condition(&answers.rules, &filter, context).unwrap();
            assert!(
                translated.iter().flatten().any(|literal| matches!(literal, Literal::Neg(_))),
                "a negated land type is one of the pick bodies: {translated:?}"
            );
        })
        .unwrap();
    }

    #[test]
    fn of_holder_grounds_to_the_holder_entity() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let context = events::AbilityContext {
            spell_or_ability: *bears,
        };
        game.read_rules(|answers, _| {
            assert_eq!(
                translate_pick_condition(
                    &answers.rules,
                    &effects::Filter::from(
                        vocabulary::card_text::color(cards::Color::Green).of(vocabulary::THIS)
                    ),
                    context,
                ),
                Ok(vec![vec![Literal::Pos(Atom {
                    rel: datalog::Solver::CONSIDERED_COLOR,
                    terms: vec![
                        Term::Val(Value::Entity((*bears).to_bits())),
                        Term::Val(Value::Sym(datalog::Solver::color_name(cards::Color::Green))),
                    ],
                })]])
            );
        })
        .unwrap();
    }

    #[test]
    fn in_zone_of_you_grounds_to_the_context_controllers_zone() {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let context = events::AbilityContext {
            spell_or_ability: *bears,
        };
        game.read_rules(|answers, _| {
            assert_eq!(
                translate_pick_condition(
                    &answers.rules,
                    &effects::in_zone(crate::GRAVEYARD.of(vocabulary::YOU)),
                    context,
                ),
                Ok(vec![vec![Literal::Pos(Atom {
                    rel: datalog::Solver::IN_ZONE,
                    terms: vec![
                        SUBJECT,
                        Term::Val(Value::Sym("Graveyard")),
                        Term::Val(Value::Entity(p1.id.to_bits())),
                    ],
                })]])
            );
        })
        .unwrap();
    }

    #[test]
    fn unsupported_in_zone_of_is_reported() {
        let (mut game, [p1, _]) = MockGame::new([P1.hand([GRIZZLY_BEARS]), P2]);
        let player_context = events::AbilityContext {
            spell_or_ability: *p1,
        };
        game.read_rules(|answers, _| {
            let any_hand = effects::in_zone(HAND.of(vocabulary::ANY));
            assert_eq!(
                translate_pick_condition(&answers.rules, &any_hand, player_context),
                Err(datalog::TranslationError::Untranslatable(
                    rules::Condition::InZoneOf(zones::ZoneName::Hand, rules::Players::All)
                ))
            );
        })
        .unwrap();
    }

    #[test]
    fn any_splits_into_one_body_per_branch() {
        let (mut game, _) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let context = events::AbilityContext {
            spell_or_ability: Entity::PLACEHOLDER,
        };
        game.read_rules(|answers, _| {
            let bodies =
                translate_pick_condition(&answers.rules, &effects::any_target(), context).unwrap();
            assert_eq!(
                bodies.len(),
                3,
                "creatures, planeswalkers and players match separately"
            );
            assert!(
                bodies.iter().any(|body| body.iter().any(|literal| matches!(
                    literal,
                    Literal::Pos(atom) if *atom.rel == *datalog::Solver::PLAYER_FACT
                ))),
                "the player branch reads the player fact"
            );
        })
        .unwrap();
    }

    #[test]
    fn an_unresolvable_is_never_matches_while_its_negation_always_does() {
        let (mut game, _) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let context = events::AbilityContext {
            spell_or_ability: Entity::PLACEHOLDER,
        };
        game.read_rules(|answers, _| {
            assert_eq!(
                translate_pick_condition(
                    &answers.rules,
                    &effects::Filter::from(crate::THIS),
                    context
                ),
                Ok(Vec::new()),
                "nothing is the missing source entity"
            );
            assert_eq!(
                translate_pick_condition(
                    &answers.rules,
                    &!effects::Filter::from(crate::THIS),
                    context
                ),
                Ok(vec![Vec::new()]),
                "everything is not the missing source entity"
            );
        })
        .unwrap();
    }

    #[test]
    fn relative_power_is_grounded_against_the_ability_source() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let context = events::AbilityContext {
            spell_or_ability: *bears,
        };
        let lesser_power = effects::creature()
            & rules::power().is(rules::less_than(rules::power().of(vocabulary::THIS)));
        game.read_rules(|answers, _| {
            let translated = translate_pick_condition(&answers.rules, &lesser_power, context);
            assert!(translated.is_ok(), "{translated:?}");
            let literals = &translated.unwrap()[0];
            assert!(literals.iter().any(|literal| {
                let Literal::Pos(atom) = literal else {
                    return false;
                };
                atom.terms.iter().any(|term| *term == Term::Val(Value::Entity(bears.to_bits())))
            }));
        })
        .unwrap();
    }

    #[test]
    fn shared_zone_in_zone_of_translates_by_location() {
        let (mut game, [_p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let context = events::AbilityContext {
            spell_or_ability: Entity::PLACEHOLDER,
        };
        game.read_rules(|answers, _| {
            assert_eq!(
                translate_pick_condition(
                    &answers.rules,
                    &rules::Condition::InZoneOf(
                        vocabulary::terms::ZoneName::Exile,
                        rules::Players::All
                    ),
                    context,
                ),
                Ok(vec![datalog::Solver::shared_zone_literals(
                    zones::ZoneName::Exile,
                    datalog::Solver::X_VAR,
                )]),
                "shared zones (exile, stack) translate by location only",
            );
        })
        .unwrap();
    }

    #[test]
    fn same_owner_as_the_spell_translates_to_the_owner_fact() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let context = events::AbilityContext {
            spell_or_ability: *p1,
        };
        game.read_rules(|answers, _| {
            assert_eq!(
                translate_pick_condition(
                    &answers.rules,
                    &rules::points_to::<cards::Owner>(rules::ArgRef::OwnerOf(
                        events::AbilityContext::SPELL_OR_ABILITY
                    )),
                    context,
                ),
                Ok(vec![vec![Literal::Pos(Atom {
                    rel: datalog::Solver::OWNER,
                    terms: [
                        Term::Var(datalog::Solver::X_VAR),
                        Term::Val(Value::Entity(p1.id.to_bits())),
                    ]
                    .to_vec(),
                })]]),
                "702.140a: same owner as this spell grounds the spell's owner"
            );
        })
        .unwrap();
    }
}
