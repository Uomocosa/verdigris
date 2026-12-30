use crate::cards;
use crate::players;
use crate::rules;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;

use crate::datalog;

pub fn translate_subject_condition(
    condition: &rules::Condition,
    holder: Option<rules::ArgRef>,
    subject: &'static str,
) -> Result<Option<Vec<Literal>>, datalog::TranslationError> {
    let term = Term::Var(subject);
    let positive = |relation: frogmyr::Rel, name: &'static str| {
        vec![Literal::Pos(Atom {
            rel: relation,
            terms: vec![term, Term::Val(Value::Sym(name))],
        })]
    };
    match condition {
        rules::Condition::HasKeyword(id) => Ok(Some(positive(
            datalog::Solver::CONSIDERED_HAS_KEYWORD,
            **id,
        ))),
        rules::Condition::HasDesignation(designation) => {
            let vocabulary::terms::Designation(name) = *designation;
            Ok(Some(positive(datalog::Solver::HAS_DESIGNATION, name)))
        }
        rules::Condition::NameIs(name) => Ok(Some(positive(
            datalog::Solver::NAME,
            vocabulary::datalog::Symbols::interned_name(name.as_str()),
        ))),
        rules::Condition::Characteristic(characteristic, comparison) => {
            Ok(Some(datalog::Solver::translate_characteristic_condition(
                condition,
                *characteristic,
                comparison,
                holder,
                subject,
            )?))
        }
        rules::Condition::PlayerValue(quantity, comparison) => {
            Ok(Some(datalog::Solver::translate_player_value_condition(
                condition, *quantity, comparison, subject,
            )?))
        }
        rules::Condition::CardType(card_type) => Ok(Some(positive(
            datalog::Solver::CONSIDERED_CARD_TYPE,
            datalog::Solver::card_type_name(*card_type),
        ))),
        rules::Condition::Color(color) => Ok(Some(positive(
            datalog::Solver::CONSIDERED_COLOR,
            datalog::Solver::color_name(*color),
        ))),
        rules::Condition::Has(component)
            if *component == rules::ComponentRef::of::<players::Player>() =>
        {
            let atom = Atom {
                rel: datalog::Solver::PLAYER_FACT,
                terms: vec![term],
            };
            Ok(Some(vec![Literal::Pos(atom)]))
        }
        rules::Condition::Has(component) => {
            let component_name = if *component == rules::ComponentRef::of::<cards::Creature>() {
                datalog::Solver::CREATURE
            } else if *component == rules::ComponentRef::of::<cards::OnBattlefield>() {
                datalog::Solver::ON_BATTLEFIELD
            } else if *component == rules::ComponentRef::of::<cards::Tapped>() {
                datalog::Solver::TAPPED
            } else if *component == rules::ComponentRef::of::<cards::SummoningSick>() {
                datalog::Solver::SUMMONING_SICK
            } else if *component == rules::ComponentRef::of::<cards::Commander>() {
                vocabulary::datalog::constants::COMMANDER
            } else if *component == rules::ComponentRef::of::<cards::CardDefinition>() {
                vocabulary::datalog::constants::CARD_DEFINITION
            } else if *component == rules::ComponentRef::of::<cards::Token>() {
                "token"
            } else if *component == rules::ComponentRef::of::<cards::Attacking>() {
                "attacking"
            } else if *component == rules::ComponentRef::of::<cards::Blocked>() {
                "blocked"
            } else {
                return Err(datalog::TranslationError::Untranslatable(condition.clone()));
            };
            Ok(Some(positive(datalog::Solver::HAS, component_name)))
        }
        rules::Condition::Subtype(subtype) => Ok(Some(positive(
            datalog::Solver::CONSIDERED_SUBTYPE,
            **subtype,
        ))),
        rules::Condition::Supertype(supertype) => Ok(Some(positive(
            datalog::Solver::CONSIDERED_SUPERTYPE,
            datalog::Solver::supertype_name(*supertype),
        ))),
        rules::Condition::PointsTo(..) => Ok(datalog::Solver::translate_points_to_subject(
            condition, holder, subject,
        )),
        rules::Condition::IsOneOfThesePlayers(set) => Ok(
            datalog::Solver::translate_subject_is_one_of_these_players(*set, subject),
        ),
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::datalog;
    use crate::events;
    use crate::keywords;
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
                rel: datalog::Solver::CONSIDERED_HAS_KEYWORD,
                terms: vec![
                    Term::Var(subject),
                    Term::Val(Value::Sym(*keywords::flying().id)),
                ],
            })]
        };
        assert_eq!(
            translate_subject_condition(&flying, None, datalog::Solver::X_VAR),
            Ok(Some(flying_atom(datalog::Solver::X_VAR)))
        );
        assert_eq!(
            translate_subject_condition(&flying, None, datalog::Solver::Y_VAR),
            Ok(Some(flying_atom(datalog::Solver::Y_VAR)))
        );
        let power_check = rules::power().is(rules::Value(3).or_more());
        assert_eq!(
            translate_subject_condition(&power_check, None, datalog::Solver::X_VAR),
            Ok(Some(vec![
                Literal::Pos(Atom {
                    rel: datalog::Solver::CONSIDERED_CHARACTERISTIC,
                    terms: vec![
                        Term::Var(datalog::Solver::X_VAR),
                        Term::Val(Value::Sym("Power")),
                        Term::Var("N"),
                    ],
                }),
                Literal::Cmp(Term::Var("N"), CmpOp::Ge, Term::Val(Value::Int(3))),
            ]))
        );
        assert_eq!(
            translate_subject_condition(
                &rules::Condition::from(vocabulary::card_text::card_type(cards::CardType::Land)),
                None,
                datalog::Solver::X_VAR
            ),
            Ok(Some(vec![Literal::Pos(Atom {
                rel: datalog::Solver::CONSIDERED_CARD_TYPE,
                terms: vec![
                    Term::Var(datalog::Solver::X_VAR),
                    Term::Val(Value::Sym(datalog::Solver::LAND)),
                ],
            })]))
        );
        let color_relation = datalog::Solver::CONSIDERED_COLOR;
        assert_eq!(
            translate_subject_condition(
                &rules::Condition::from(vocabulary::card_text::color(cards::Color::Black)),
                None,
                datalog::Solver::X_VAR
            ),
            Ok(Some(vec![Literal::Pos(Atom {
                rel: color_relation,
                terms: vec![
                    Term::Var(datalog::Solver::X_VAR),
                    Term::Val(Value::Sym("Black")),
                ],
            })]))
        );
        assert_eq!(
            translate_subject_condition(
                &rules::has::<cards::Creature>(),
                None,
                datalog::Solver::X_VAR
            ),
            Ok(Some(vec![Literal::Pos(Atom {
                rel: datalog::Solver::HAS,
                terms: vec![
                    Term::Var(datalog::Solver::X_VAR),
                    Term::Val(Value::Sym(datalog::Solver::CREATURE)),
                ],
            })]))
        );
        assert_eq!(
            translate_subject_condition(
                &rules::has::<players::Player>(),
                None,
                datalog::Solver::X_VAR
            ),
            Ok(Some(vec![Literal::Pos(Atom {
                rel: datalog::Solver::PLAYER_FACT,
                terms: vec![Term::Var(datalog::Solver::X_VAR)],
            })]))
        );
        for condition in [
            rules::has_priority(rules::ArgId("other")),
            rules::Condition::True,
        ] {
            assert_eq!(
                translate_subject_condition(&condition, None, datalog::Solver::X_VAR),
                Ok(None)
            );
        }
    }

    #[test]
    fn points_to_against_the_holder_controller_joins_on_the_controller() {
        let holder = Some(rules::ArgRef::Arg(events::BecomeTarget::TARGETED_BY));
        let controller = events::BecomeTarget::TARGETED_BY.controller();
        assert_eq!(
            translate_subject_condition(
                &rules::points_to::<cards::Controller>(controller),
                holder,
                datalog::Solver::X_VAR
            ),
            Ok(Some(vec![
                Literal::Pos(Atom {
                    rel: datalog::Solver::CONTROLLER,
                    terms: vec![Term::Var(datalog::Solver::X_VAR), Term::Var("W"),],
                }),
                Literal::Pos(Atom {
                    rel: datalog::Solver::CONTROLLER,
                    terms: vec![Term::Var(datalog::Solver::Y_VAR), Term::Var("W"),],
                }),
            ]))
        );
        assert_eq!(
            translate_subject_condition(
                &rules::points_to::<cards::Controller>(controller),
                None,
                datalog::Solver::X_VAR
            ),
            Ok(None)
        );
    }
}
