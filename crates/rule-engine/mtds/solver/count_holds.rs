use frogmyr::Atom;
use frogmyr::CmpOp;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;

use crate::datalog;
use crate::rules;

const OBJECT: &str = "O";
const COUNT: &str = "N";

pub fn count_holds(
    filter: &rules::Condition,
    comparison: &rules::Comparison,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    candidate: &Atom,
    holds: &mut Vec<Rule>,
    next_hold: &mut usize,
) -> Result<Atom, datalog::TranslationError> {
    let head = datalog::Solver::holds_head(*next_hold);
    *next_hold = next_hold.saturating_add(1);
    let (threshold, operator) = match comparison {
        rules::Comparison::OrMore(threshold) => (*threshold, CmpOp::Ge),
        rules::Comparison::OrLess(threshold) => (*threshold, CmpOp::Le),
        rules::Comparison::Exactly(threshold) => (*threshold, CmpOp::Eq),
        rules::Comparison::GreaterThan(threshold) => (*threshold, CmpOp::Gt),
        rules::Comparison::LessThan(threshold) => (*threshold, CmpOp::Lt),
        rules::Comparison::Characteristic(..) | rules::Comparison::PlayerQuantity(..) => {
            return Err(datalog::TranslationError::Untranslatable(
                rules::Condition::CountOf(Box::new(filter.clone()), comparison.clone()),
            ));
        }
    };
    let is_always_true =
        (operator == CmpOp::Ge && threshold <= 0) || (operator == CmpOp::Gt && threshold < 0);
    let is_never_true = ((operator == CmpOp::Le || operator == CmpOp::Eq) && threshold < 0)
        || (operator == CmpOp::Lt && threshold <= 0);
    if is_always_true {
        holds.push(Rule {
            head: head.clone(),
            body: vec![Literal::Pos(candidate.clone())],
        });
        return Ok(head);
    }
    if is_never_true {
        return Ok(head);
    }
    let uses_existence_shortcut =
        (operator == CmpOp::Ge && threshold == 1) || (operator == CmpOp::Gt && threshold == 0);
    let is_zero_only = (threshold == 0 && matches!(operator, CmpOp::Eq | CmpOp::Le))
        || (operator == CmpOp::Lt && threshold == 1);
    let uses_count_literal = !uses_existence_shortcut && !is_zero_only;
    let is_true_at_zero = comparison.holds(0);
    let mut body = vec![Literal::Pos(candidate.clone())];
    let parts = match filter {
        rules::Condition::All(children) => children.clone(),
        single => vec![single.clone()],
    };
    let mut counted = Vec::new();
    let mut existence_literals = Vec::new();
    for part in &parts {
        let literals = datalog::Solver::count_part_literals(part, card, holder, OBJECT)?;
        if uses_existence_shortcut {
            body.extend(literals);
        } else if uses_count_literal {
            let atoms = literals
                .into_iter()
                .map(|literal| match literal {
                    Literal::Pos(atom) => Ok(atom),
                    _ => Err(datalog::TranslationError::Untranslatable(part.clone())),
                })
                .collect::<Result<Vec<_>, _>>()?;
            counted.extend(atoms);
        } else {
            existence_literals.extend(literals);
        }
    }
    if uses_count_literal {
        body.push(Literal::Count {
            output: COUNT,
            body: counted.clone(),
        });
        body.push(Literal::Cmp(
            Term::Var(COUNT),
            operator,
            Term::Val(Value::Int(i64::from(threshold))),
        ));
    }
    if uses_existence_shortcut || uses_count_literal {
        holds.push(Rule {
            head: head.clone(),
            body,
        });
    }
    if is_true_at_zero {
        let exists_head = datalog::Solver::holds_head(*next_hold);
        *next_hold = next_hold.saturating_add(1);
        let mut exists_body = vec![Literal::Pos(candidate.clone())];
        if uses_count_literal {
            exists_body.extend(counted.into_iter().map(Literal::Pos));
        } else {
            exists_body.extend(existence_literals);
        }
        holds.push(Rule {
            head: exists_head.clone(),
            body: exists_body,
        });
        holds.push(Rule {
            head: head.clone(),
            body: vec![Literal::Pos(candidate.clone()), Literal::Neg(exists_head)],
        });
    }
    Ok(head)
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::datalog;
    use crate::events;
    use crate::rules;
    use crate::testing;

    use super::count_holds;

    #[test]
    fn test_usage() {
        let candidate = testing::play_candidate();
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let lands = rules::Condition::from(magic_vocabulary::card_text::card_type(
            cards::CardType::Land,
        ));
        let head = count_holds(
            &lands,
            &rules::Comparison::OrMore(1),
            &rules::ArgRef::Arg(events::Play::CARD),
            &rules::ArgRef::Arg(events::Play::PLAYER),
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(head, datalog::Solver::holds_head(0));
        assert_eq!(holds.len(), 1);
        assert_eq!(next_hold, 1);
    }

    #[test]
    fn at_least_two_holds_count_distinct_matching_objects() {
        let candidate = testing::play_candidate();
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let creatures = rules::Condition::from(magic_vocabulary::card_text::card_type(
            cards::CardType::Creature,
        ));
        let head = count_holds(
            &creatures,
            &rules::Comparison::OrMore(2),
            &rules::ArgRef::Arg(events::Play::CARD),
            &rules::ArgRef::Arg(events::Play::PLAYER),
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(head, datalog::Solver::holds_head(0));
        assert_eq!(next_hold, 1);
        assert!(
            holds[0]
                .body
                .iter()
                .any(|literal| matches!(literal, frogmyr::Literal::Cmp(_, frogmyr::CmpOp::Ge, _)))
        );
        assert!(
            holds[0].body.iter().any(|literal| matches!(literal, frogmyr::Literal::Count { .. }))
        );
    }

    #[test]
    fn exactly_one_holds_count_with_an_equality_comparison() {
        let candidate = testing::play_candidate();
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let creatures = rules::Condition::from(magic_vocabulary::card_text::card_type(
            cards::CardType::Creature,
        ));
        let head = count_holds(
            &creatures,
            &rules::Comparison::Exactly(1),
            &rules::ArgRef::Arg(events::Play::CARD),
            &rules::ArgRef::Arg(events::Play::PLAYER),
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(head, datalog::Solver::holds_head(0));
        assert_eq!(next_hold, 1);
        assert_eq!(holds.len(), 1);
        assert!(holds[0].body.iter().any(|literal| matches!(
            literal,
            frogmyr::Literal::Cmp(
                _,
                frogmyr::CmpOp::Eq,
                frogmyr::Term::Val(frogmyr::Value::Int(1))
            )
        )));
        assert!(
            holds[0].body.iter().any(|literal| matches!(literal, frogmyr::Literal::Count { .. }))
        );
    }

    #[test]
    fn or_less_one_holds_add_a_negated_existence_rule_for_zero() {
        let candidate = testing::play_candidate();
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let creatures = rules::Condition::from(magic_vocabulary::card_text::card_type(
            cards::CardType::Creature,
        ));
        let head = count_holds(
            &creatures,
            &rules::Comparison::OrLess(1),
            &rules::ArgRef::Arg(events::Play::CARD),
            &rules::ArgRef::Arg(events::Play::PLAYER),
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(head, datalog::Solver::holds_head(0));
        assert_eq!(next_hold, 2);
        assert_eq!(holds.len(), 3);
        assert!(holds[0].body.iter().any(|literal| matches!(
            literal,
            frogmyr::Literal::Cmp(
                _,
                frogmyr::CmpOp::Le,
                frogmyr::Term::Val(frogmyr::Value::Int(1))
            )
        )));
        assert_eq!(holds[1].head, datalog::Solver::holds_head(1));
        assert!(holds[1].body.contains(&frogmyr::Literal::Pos(candidate.clone())));
        assert_eq!(
            holds[2],
            frogmyr::Rule {
                head: datalog::Solver::holds_head(0),
                body: vec![
                    frogmyr::Literal::Pos(candidate),
                    frogmyr::Literal::Neg(datalog::Solver::holds_head(1)),
                ],
            }
        );
    }

    #[test]
    fn trivial_counts_normalise_to_a_candidate_rule_or_no_rule() {
        let candidate = testing::play_candidate();
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let creatures = rules::Condition::from(magic_vocabulary::card_text::card_type(
            cards::CardType::Creature,
        ));
        let head = count_holds(
            &creatures,
            &rules::Comparison::OrMore(0),
            &rules::ArgRef::Arg(events::Play::CARD),
            &rules::ArgRef::Arg(events::Play::PLAYER),
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(head, datalog::Solver::holds_head(0));
        assert_eq!(next_hold, 1);
        assert_eq!(
            holds,
            vec![frogmyr::Rule {
                head: datalog::Solver::holds_head(0),
                body: vec![frogmyr::Literal::Pos(candidate.clone())],
            }]
        );
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let head = count_holds(
            &creatures,
            &rules::Comparison::LessThan(0),
            &rules::ArgRef::Arg(events::Play::CARD),
            &rules::ArgRef::Arg(events::Play::PLAYER),
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(head, datalog::Solver::holds_head(0));
        assert_eq!(next_hold, 1);
        assert_eq!(holds, Vec::<frogmyr::Rule>::new());
    }
}
