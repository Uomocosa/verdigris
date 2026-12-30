use magic_vocabulary::logic::ComponentIdentity;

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
            let magic_vocabulary::terms::Designation(name) = *designation;
            Ok(Some(positive(datalog::HAS_DESIGNATION, name)))
        }
        rules::Condition::NameIs(name) => Ok(Some(positive(
            datalog::NAME,
            magic_vocabulary::datalog::Symbols::interned_name(name.as_str()),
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
            let component_name = if *component == rules::ComponentRef::of::<cards::CardDefinition>()
            {
                *cards::CardDefinition::ID
            } else if *component == rules::ComponentRef::of::<cards::PhasedOut>()
                || *component == rules::ComponentRef::of::<cards::ChosenToAttack>()
            {
                return Err(datalog::TranslationError::Untranslatable(condition.clone()));
            } else if let Some(symbol) = component.datalog_symbol() {
                symbol
            } else {
                return Err(datalog::TranslationError::Untranslatable(condition.clone()));
            };
            Ok(Some(positive(datalog::HAS, component_name)))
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
    use magic_vocabulary::logic::ComponentIdentity;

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
            translate_subject_condition(&flying, None, datalog::X_VAR),
            Ok(Some(flying_atom(datalog::X_VAR)))
        );
        assert_eq!(
            translate_subject_condition(&flying, None, datalog::Y_VAR),
            Ok(Some(flying_atom(datalog::Y_VAR)))
        );
        let power_check = rules::power().is(rules::Value(3).or_more());
        assert_eq!(
            translate_subject_condition(&power_check, None, datalog::X_VAR),
            Ok(Some(vec![
                Literal::Pos(Atom {
                    rel: datalog::Solver::CONSIDERED_CHARACTERISTIC,
                    terms: vec![
                        Term::Var(datalog::X_VAR),
                        Term::Val(Value::Sym("Power")),
                        Term::Var("N"),
                    ],
                }),
                Literal::Cmp(Term::Var("N"), CmpOp::Ge, Term::Val(Value::Int(3))),
            ]))
        );
        assert_eq!(
            translate_subject_condition(
                &rules::Condition::from(magic_vocabulary::card_text::card_type(
                    cards::CardType::Land
                )),
                None,
                datalog::X_VAR
            ),
            Ok(Some(vec![Literal::Pos(Atom {
                rel: datalog::Solver::CONSIDERED_CARD_TYPE,
                terms: vec![
                    Term::Var(datalog::X_VAR),
                    Term::Val(Value::Sym(datalog::LAND)),
                ],
            })]))
        );
        let color_relation = datalog::Solver::CONSIDERED_COLOR;
        assert_eq!(
            translate_subject_condition(
                &rules::Condition::from(magic_vocabulary::card_text::color(cards::Color::Black)),
                None,
                datalog::X_VAR
            ),
            Ok(Some(vec![Literal::Pos(Atom {
                rel: color_relation,
                terms: vec![Term::Var(datalog::X_VAR), Term::Val(Value::Sym("Black")),],
            })]))
        );
        assert_eq!(
            translate_subject_condition(&rules::has::<cards::Creature>(), None, datalog::X_VAR),
            Ok(Some(vec![Literal::Pos(Atom {
                rel: datalog::HAS,
                terms: vec![
                    Term::Var(datalog::X_VAR),
                    Term::Val(Value::Sym(*cards::Creature::ID)),
                ],
            })]))
        );
        assert_eq!(
            translate_subject_condition(&rules::has::<players::Player>(), None, datalog::X_VAR),
            Ok(Some(vec![Literal::Pos(Atom {
                rel: datalog::Solver::PLAYER_FACT,
                terms: vec![Term::Var(datalog::X_VAR)],
            })]))
        );
        for condition in [
            rules::has_priority(rules::ArgId("other")),
            rules::Condition::True,
        ] {
            assert_eq!(
                translate_subject_condition(&condition, None, datalog::X_VAR),
                Ok(None)
            );
        }
    }

    #[test]
    fn card_definition_is_answered_and_phased_out_states_are_not() {
        assert_eq!(
            translate_subject_condition(
                &rules::has::<cards::CardDefinition>(),
                None,
                datalog::X_VAR
            ),
            Ok(Some(vec![Literal::Pos(Atom {
                rel: datalog::HAS,
                terms: vec![
                    Term::Var(datalog::X_VAR),
                    Term::Val(Value::Sym(*cards::CardDefinition::ID)),
                ],
            })]))
        );
        for condition in [
            rules::has::<cards::PhasedOut>(),
            rules::has::<cards::ChosenToAttack>(),
        ] {
            assert_eq!(
                translate_subject_condition(&condition, None, datalog::X_VAR),
                Err(datalog::TranslationError::Untranslatable(condition.clone()))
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
                datalog::X_VAR
            ),
            Ok(Some(vec![
                Literal::Pos(Atom {
                    rel: datalog::CONTROLLER,
                    terms: vec![Term::Var(datalog::X_VAR), Term::Var("W"),],
                }),
                Literal::Pos(Atom {
                    rel: datalog::CONTROLLER,
                    terms: vec![Term::Var(datalog::Y_VAR), Term::Var("W"),],
                }),
            ]))
        );
        assert_eq!(
            translate_subject_condition(
                &rules::points_to::<cards::Controller>(controller),
                None,
                datalog::X_VAR
            ),
            Ok(None)
        );
    }
}
