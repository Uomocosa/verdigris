use frogmyr::Atom;
use frogmyr::CmpOp;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;

use crate::legality;
use crate::rules;

const OBJECT: &str = "O";
const DEFENDING: &str = "D";
const COUNT: &str = "N";

pub fn count_holds(
    filter: &rules::Condition,
    threshold: i32,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    candidate: &Atom,
    holds: &mut Vec<Rule>,
    next_hold: &mut usize,
) -> Result<Atom, legality::TranslationError> {
    let head = legality::DatalogLegality::holds_head(*next_hold);
    *next_hold = next_hold.saturating_add(1);
    let mut body = vec![Literal::Pos(candidate.clone())];
    let parts = match filter {
        rules::Condition::All(children) => children.clone(),
        single => vec![single.clone()],
    };
    let mut counted = Vec::new();
    for part in &parts {
        let rules::Condition::PointsTo(_, rules::ArgRef::DefendingPlayerOf(id)) = part else {
            let literals =
                legality::DatalogLegality::translate_condition(part, card, holder, OBJECT)?;
            if threshold == 1 {
                body.extend(literals);
            } else {
                let atoms = literals
                    .into_iter()
                    .map(|literal| match literal {
                        Literal::Pos(atom) => Ok(atom),
                        _ => Err(legality::TranslationError::Untranslatable(part.clone())),
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                counted.extend(atoms);
            }
            continue;
        };
        let attacker = if rules::ArgRef::Arg(*id) == *card {
            legality::DatalogLegality::CARD_VAR
        } else if rules::ArgRef::Arg(*id) == *holder {
            legality::DatalogLegality::PLAYER_VAR
        } else {
            return Err(legality::TranslationError::Untranslatable(part.clone()));
        };
        let atoms = vec![
            Atom {
                rel: vocabulary::datalog::constants::ATTACKING_PLAYER,
                terms: vec![Term::Var(attacker), Term::Var(DEFENDING)],
            },
            Atom {
                rel: legality::DatalogLegality::CONTROLLER,
                terms: vec![Term::Var(OBJECT), Term::Var(DEFENDING)],
            },
        ];
        if threshold == 1 {
            body.extend(atoms.into_iter().map(Literal::Pos));
        } else {
            counted.extend(atoms);
        }
    }
    if threshold > 1 {
        body.push(Literal::Count {
            output: COUNT,
            body: counted,
        });
        body.push(Literal::Cmp(
            Term::Var(COUNT),
            CmpOp::Ge,
            Term::Val(Value::Int(i64::from(threshold))),
        ));
    }
    holds.push(Rule {
        head: head.clone(),
        body,
    });
    Ok(head)
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::events;
    use crate::legality;
    use crate::rules;
    use crate::testing;

    use super::count_holds;

    #[test]
    fn test_usage() {
        let candidate = testing::play_candidate();
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let lands = rules::card_type(cards::CardType::Land);
        let head = count_holds(
            &lands,
            1,
            &rules::ArgRef::Arg(events::Play::CARD),
            &rules::ArgRef::Arg(events::Play::PLAYER),
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(head, legality::DatalogLegality::holds_head(0));
        assert_eq!(holds.len(), 1);
        assert_eq!(next_hold, 1);
    }

    #[test]
    fn at_least_two_holds_count_distinct_matching_objects() {
        let candidate = testing::play_candidate();
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let creatures = rules::card_type(cards::CardType::Creature);
        let head = count_holds(
            &creatures,
            2,
            &rules::ArgRef::Arg(events::Play::CARD),
            &rules::ArgRef::Arg(events::Play::PLAYER),
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(head, legality::DatalogLegality::holds_head(0));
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
}
