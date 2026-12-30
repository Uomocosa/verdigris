use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;

use crate::datalog;
use crate::rules;

const DEFENDING: &str = "D";

pub fn count_part_literals(
    part: &rules::Condition,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    counted_object: &'static str,
) -> Result<Vec<Literal>, datalog::TranslationError> {
    match part {
        rules::Condition::PointsTo(_, rules::ArgRef::DefendingPlayerOf(id)) => {
            let attacker = if rules::ArgRef::Arg(*id) == *card {
                datalog::Solver::X_VAR
            } else if rules::ArgRef::Arg(*id) == *holder {
                datalog::Solver::Y_VAR
            } else {
                return Err(datalog::TranslationError::Untranslatable(part.clone()));
            };
            Ok(vec![
                Literal::Pos(Atom {
                    rel: vocabulary::datalog::constants::ATTACKING_PLAYER,
                    terms: vec![Term::Var(attacker), Term::Var(DEFENDING)],
                }),
                Literal::Pos(Atom {
                    rel: datalog::Solver::CONTROLLER,
                    terms: vec![Term::Var(counted_object), Term::Var(DEFENDING)],
                }),
            ])
        }
        _ => datalog::Solver::translate_condition(part, card, holder, counted_object),
    }
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::datalog;
    use crate::events;
    use crate::rules;
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;

    use super::count_part_literals;

    #[test]
    fn test_usage() {
        let attacker = rules::ArgRef::Arg(events::Attack::ATTACKER);
        let part = rules::points_to::<cards::Controller>(rules::ArgRef::DefendingPlayerOf(
            events::Attack::ATTACKER,
        ));
        let literals = count_part_literals(
            &part,
            &attacker,
            &rules::ArgRef::Arg(events::Attack::PLAYER),
            "O",
        )
        .unwrap();
        assert_eq!(
            literals,
            vec![
                Literal::Pos(Atom {
                    rel: vocabulary::datalog::constants::ATTACKING_PLAYER,
                    terms: vec![Term::Var(datalog::Solver::X_VAR), Term::Var("D"),],
                }),
                Literal::Pos(Atom {
                    rel: datalog::Solver::CONTROLLER,
                    terms: vec![Term::Var("O"), Term::Var("D")],
                }),
            ]
        );
        let creatures =
            rules::Condition::from(vocabulary::card_text::card_type(cards::CardType::Creature));
        let literals = count_part_literals(
            &creatures,
            &attacker,
            &rules::ArgRef::Arg(events::Attack::PLAYER),
            "O",
        )
        .unwrap();
        assert_eq!(
            literals,
            vec![Literal::Pos(Atom {
                rel: datalog::Solver::CONSIDERED_CARD_TYPE,
                terms: vec![
                    Term::Var("O"),
                    Term::Val(frogmyr::Value::Sym(datalog::Solver::card_type_name(
                        cards::CardType::Creature
                    ),)),
                ],
            })]
        );
    }
}
