use crate::cards;
use crate::players;
use crate::rules;
use frogmyr::Atom;
use frogmyr::CmpOp;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;

use crate::legality;

pub fn translate_subject_condition(
    condition: &rules::Condition,
    holder: Option<rules::ArgRef>,
    subject: &'static str,
) -> Result<Option<Vec<Literal>>, legality::TranslationError> {
    let term = Term::Var(subject);
    let n = Term::Var("N");
    let player_term = Term::Var(legality::DatalogLegality::PLAYER_VAR);
    let positive = |relation: frogmyr::Rel, name: &'static str| {
        vec![Literal::Pos(Atom {
            rel: relation,
            terms: vec![term, Term::Val(Value::Sym(name))],
        })]
    };
    match condition {
        rules::Condition::HasKeyword(id) => {
            Ok(Some(positive(legality::DatalogLegality::HAS_KEYWORD, **id)))
        }
        rules::Condition::Characteristic(characteristic, comparison) => {
            let name = match characteristic {
                rules::Characteristic::Power => "Power",
                rules::Characteristic::Toughness => "Toughness",
            };
            let (operator, threshold) = match *comparison {
                rules::Comparison::OrMore(threshold) => (CmpOp::Ge, threshold),
                rules::Comparison::OrLess(threshold) => (CmpOp::Le, threshold),
                rules::Comparison::Exactly(threshold) => (CmpOp::Eq, threshold),
                rules::Comparison::GreaterThan(threshold) => (CmpOp::Gt, threshold),
                rules::Comparison::LessThan(threshold) => (CmpOp::Lt, threshold),
            };
            Ok(Some(vec![
                Literal::Pos(Atom {
                    rel: legality::DatalogLegality::CHARACTERISTIC,
                    terms: vec![term, Term::Val(Value::Sym(name)), n],
                }),
                Literal::Cmp(n, operator, Term::Val(Value::Int(i64::from(threshold)))),
            ]))
        }
        rules::Condition::CardType(card_type) => Ok(Some(positive(
            legality::DatalogLegality::CARD_TYPE,
            legality::DatalogLegality::card_type_name(*card_type),
        ))),
        rules::Condition::Color(color) => Ok(Some(positive(
            frogmyr::Rel("color"),
            legality::DatalogLegality::color_name(*color),
        ))),
        rules::Condition::Has(component)
            if *component == rules::ComponentRef::of::<players::Player>() =>
        {
            let atom = Atom {
                rel: legality::DatalogLegality::PLAYER_FACT,
                terms: vec![term],
            };
            Ok(Some(vec![Literal::Pos(atom)]))
        }
        rules::Condition::Has(component) => {
            let component_name = if *component == rules::ComponentRef::of::<cards::Creature>() {
                legality::DatalogLegality::CREATURE
            } else if *component == rules::ComponentRef::of::<cards::OnBattlefield>() {
                legality::DatalogLegality::ON_BATTLEFIELD
            } else if *component == rules::ComponentRef::of::<cards::Tapped>() {
                legality::DatalogLegality::TAPPED
            } else if *component == rules::ComponentRef::of::<cards::SummoningSick>() {
                legality::DatalogLegality::SUMMONING_SICK
            } else if *component == rules::ComponentRef::of::<cards::Token>() {
                "token"
            } else if *component == rules::ComponentRef::of::<cards::Attacking>() {
                "attacking"
            } else {
                return Err(legality::TranslationError::Untranslatable(
                    condition.clone(),
                ));
            };
            Ok(Some(positive(
                legality::DatalogLegality::HAS,
                component_name,
            )))
        }
        rules::Condition::Subtype(subtype) => {
            Ok(Some(positive(frogmyr::Rel("subtype"), **subtype)))
        }
        rules::Condition::Supertype(supertype) => Ok(Some(positive(
            frogmyr::Rel("supertype"),
            legality::DatalogLegality::supertype_name(*supertype),
        ))),
        rules::Condition::PointsTo(component, reference)
            if *component == rules::ComponentRef::relation::<cards::Controller>()
                && let Some(held) = holder
                && matches!(
                    reference,
                    rules::ArgRef::ControllerOf(id) if rules::ArgRef::Arg(*id) == held
                ) =>
        {
            let mut joined = vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::CONTROLLER,
                terms: vec![term, Term::Var("W")],
            })];
            joined.push(Literal::Pos(Atom {
                rel: legality::DatalogLegality::CONTROLLER,
                terms: vec![player_term, Term::Var("W")],
            }));
            Ok(Some(joined))
        }
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::events;
    use crate::keywords;
    use crate::legality;
    use crate::players;
    use crate::rules;
    use frogmyr::Atom;
    use frogmyr::CmpOp;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    use super::translate_subject_condition;

    #[test]
    fn test_usage() {
        let flying = rules::has_keyword(keywords::flying().id);
        let flying_atom = |subject: &'static str| {
            vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::HAS_KEYWORD,
                terms: vec![
                    Term::Var(subject),
                    Term::Val(Value::Sym(*keywords::flying().id)),
                ],
            })]
        };
        assert_eq!(
            translate_subject_condition(&flying, None, legality::DatalogLegality::CARD_VAR),
            Ok(Some(flying_atom(legality::DatalogLegality::CARD_VAR)))
        );
        assert_eq!(
            translate_subject_condition(&flying, None, legality::DatalogLegality::PLAYER_VAR),
            Ok(Some(flying_atom(legality::DatalogLegality::PLAYER_VAR)))
        );
        let power_check = rules::power().is(rules::Value(3).or_more());
        assert_eq!(
            translate_subject_condition(&power_check, None, legality::DatalogLegality::CARD_VAR),
            Ok(Some(vec![
                Literal::Pos(Atom {
                    rel: legality::DatalogLegality::CHARACTERISTIC,
                    terms: vec![
                        Term::Var(legality::DatalogLegality::CARD_VAR),
                        Term::Val(Value::Sym("Power")),
                        Term::Var("N"),
                    ],
                }),
                Literal::Cmp(Term::Var("N"), CmpOp::Ge, Term::Val(Value::Int(3))),
            ]))
        );
        assert_eq!(
            translate_subject_condition(
                &rules::card_type(cards::CardType::Land),
                None,
                legality::DatalogLegality::CARD_VAR
            ),
            Ok(Some(vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::CARD_TYPE,
                terms: vec![
                    Term::Var(legality::DatalogLegality::CARD_VAR),
                    Term::Val(Value::Sym(legality::DatalogLegality::LAND)),
                ],
            })]))
        );
        let (color_relation, _) = legality::relations::color(0, "Black");
        assert_eq!(
            translate_subject_condition(
                &rules::color(cards::Color::Black),
                None,
                legality::DatalogLegality::CARD_VAR
            ),
            Ok(Some(vec![Literal::Pos(Atom {
                rel: color_relation,
                terms: vec![
                    Term::Var(legality::DatalogLegality::CARD_VAR),
                    Term::Val(Value::Sym("Black")),
                ],
            })]))
        );
        assert_eq!(
            translate_subject_condition(
                &rules::has::<cards::Creature>(),
                None,
                legality::DatalogLegality::CARD_VAR
            ),
            Ok(Some(vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::HAS,
                terms: vec![
                    Term::Var(legality::DatalogLegality::CARD_VAR),
                    Term::Val(Value::Sym(legality::DatalogLegality::CREATURE)),
                ],
            })]))
        );
        assert_eq!(
            translate_subject_condition(
                &rules::has::<players::Player>(),
                None,
                legality::DatalogLegality::CARD_VAR
            ),
            Ok(Some(vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::PLAYER_FACT,
                terms: vec![Term::Var(legality::DatalogLegality::CARD_VAR)],
            })]))
        );
        for condition in [
            rules::has_priority(rules::ArgId("other")),
            rules::Condition::True,
        ] {
            assert_eq!(
                translate_subject_condition(&condition, None, legality::DatalogLegality::CARD_VAR),
                Ok(None)
            );
        }
    }

    #[test]
    fn points_to_against_the_holder_controller_joins_on_the_controller() {
        let holder = Some(rules::ArgRef::Arg(events::BecomeTarget::SPELL_OR_ABILITY));
        let controller = events::BecomeTarget::SPELL_OR_ABILITY.controller();
        assert_eq!(
            translate_subject_condition(
                &rules::points_to::<cards::Controller>(controller),
                holder,
                legality::DatalogLegality::CARD_VAR
            ),
            Ok(Some(vec![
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
            ]))
        );
        assert_eq!(
            translate_subject_condition(
                &rules::points_to::<cards::Controller>(controller),
                None,
                legality::DatalogLegality::CARD_VAR
            ),
            Ok(None)
        );
    }
}
