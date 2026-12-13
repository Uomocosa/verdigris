use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::events;
use crate::legality;
use crate::rules;

pub fn happened_holds(
    condition: &rules::Condition,
    candidate: &Atom,
    holds: &mut Vec<Rule>,
    next_hold: &mut usize,
) -> Result<Atom, legality::TranslationError> {
    let (pattern, in_current_turn) = match condition {
        rules::Condition::Happened(pattern, rules::Window::ThisTurn) => (pattern, true),
        rules::Condition::Happened(pattern, rules::Window::Ever) => (pattern, false),
        #[rustfmt::skip]
        rules::Condition::Happened(_, rules::Window::SinceBeginningOfYourLast(_) | rules::Window::ThisCombat) => {
            return Err(legality::TranslationError::Untranslatable(
                condition.clone(),
            ));
        }
        other => return Err(legality::TranslationError::Untranslatable(other.clone())),
    };
    let head = legality::DatalogLegality::holds_head(*next_hold);
    *next_hold = next_hold.saturating_add(1);
    let vars = |n: &[&'static str]| n.iter().map(|name| Term::Var(name)).collect::<Vec<_>>();
    let mut body = vec![Literal::Pos(candidate.clone())];
    if in_current_turn {
        body.push(Literal::Pos(Atom {
            rel: legality::DatalogLegality::TURN_NUMBER,
            terms: vars(&["T"]),
        }));
    }
    let mut inner = pattern;
    while let rules::EventPattern::Count { of, .. } = inner {
        inner = of;
    }
    let comparison = match pattern {
        rules::EventPattern::Count { comparison, .. } => comparison.clone(),
        _ => rules::Comparison::OrMore(1),
    };
    let candidate_is_cast =
        candidate.terms.first() == Some(&Term::Val(Value::Sym(*events::Cast::ID)));
    match inner {
        rules::EventPattern::Cast { .. } => {
            body.extend(legality::DatalogLegality::happened_cast_count(
                condition,
                &comparison,
                candidate_is_cast,
            )?);
        }
        rules::EventPattern::Died { subject } => {
            body.push(Literal::Pos(Atom {
                rel: legality::DatalogLegality::DID_PUT_INTO_GRAVEYARD,
                terms: vars(&["T", "S", "O", "DC"]),
            }));
            body.push(Literal::Pos(Atom {
                rel: legality::DatalogLegality::WAS,
                terms: vec![
                    Term::Var("S"),
                    Term::Var("O"),
                    Term::Val(Value::Sym("Zone")),
                    Term::Val(Value::Sym("Battlefield")),
                ],
            }));
            let checks: Vec<rules::Condition> = match &***subject {
                rules::Condition::All(children) => children.clone(),
                single => vec![single.clone()],
            };
            for check in &checks {
                let Some(literals) =
                    legality::DatalogLegality::translate_subject_condition(check, None, "O")?
                else {
                    return Err(legality::TranslationError::Untranslatable(
                        condition.clone(),
                    ));
                };
                body.extend(literals);
            }
        }
        rules::EventPattern::Provided(provided) => {
            return legality::DatalogLegality::happened_provided_holds(
                condition,
                provided,
                &comparison,
                candidate,
                &body,
                &head,
                holds,
            );
        }
        rules::EventPattern::Count { .. } | rules::EventPattern::Never => {
            return Err(legality::TranslationError::Untranslatable(
                condition.clone(),
            ));
        }
    }
    holds.push(Rule {
        head: head.clone(),
        body,
    });
    Ok(head)
}

#[cfg(test)]
mod tests {
    use crate::PLAYER;
    use crate::cards;
    use crate::effects;
    use crate::events;
    use crate::legality;
    use crate::rules;
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    use super::happened_holds;
    use crate::testing;

    #[test]
    fn test_usage() {
        let candidate = testing::play_candidate();
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let condition =
            rules::happened(rules::cast_by(PLAYER).count().is(rules::Value(2).or_more()))
                .this_turn();
        let root = happened_holds(&condition, &candidate, &mut holds, &mut next_hold).unwrap();
        assert_eq!(root, legality::DatalogLegality::holds_head(0));
        assert_eq!(next_hold, 1);
        assert_eq!(holds.len(), 1);
        let count = Literal::Count {
            output: "N",
            body: vec![Atom {
                rel: legality::DatalogLegality::DID_CAST,
                terms: vec![
                    Term::Var("T"),
                    Term::Var("S"),
                    Term::Var("DC"),
                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
                ],
            }],
        };
        assert!(
            holds[0].body.contains(&count),
            "the cast count reads did_cast for the holder"
        );
        assert!(holds[0].body.contains(&Literal::Pos(Atom {
            rel: legality::DatalogLegality::TURN_NUMBER,
            terms: vec![Term::Var("T")],
        })));
        assert!(holds[0].body.contains(&Literal::Cmp(
            Term::Var("N"),
            frogmyr::CmpOp::Ge,
            Term::Val(Value::Int(2)),
        )));
    }

    #[test]
    fn happened_cast_count_includes_the_candidate_cast() {
        let candidate = legality::DatalogLegality::candidate_for::<events::Cast>().head;
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let condition =
            rules::happened(rules::cast_by(PLAYER).count().is(rules::Value(2).or_more()))
                .this_turn();
        happened_holds(&condition, &candidate, &mut holds, &mut next_hold).unwrap();
        assert_eq!(holds.len(), 1);
        assert!(holds[0].body.contains(&Literal::Cmp(
            Term::Var("N"),
            frogmyr::CmpOp::Ge,
            Term::Val(Value::Int(1)),
        )));
    }

    #[test]
    fn happened_died_joins_burial_and_battlefield_zone() {
        let candidate = testing::play_candidate();
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let condition = rules::happened(effects::creature().died()).this_turn();
        let root = happened_holds(&condition, &candidate, &mut holds, &mut next_hold).unwrap();
        assert_eq!(root, legality::DatalogLegality::holds_head(0));
        assert_eq!(holds.len(), 1);
        assert!(holds[0].body.contains(&Literal::Pos(Atom {
            rel: legality::DatalogLegality::DID_PUT_INTO_GRAVEYARD,
            terms: vec![
                Term::Var("T"),
                Term::Var("S"),
                Term::Var("O"),
                Term::Var("DC"),
            ],
        })));
        assert!(holds[0].body.contains(&Literal::Pos(Atom {
            rel: legality::DatalogLegality::WAS,
            terms: vec![
                Term::Var("S"),
                Term::Var("O"),
                Term::Val(Value::Sym("Zone")),
                Term::Val(Value::Sym("Battlefield")),
            ],
        })));
        assert!(holds[0].body.contains(&Literal::Pos(Atom {
            rel: legality::DatalogLegality::CARD_TYPE,
            terms: vec![
                Term::Var("O"),
                Term::Val(Value::Sym(legality::DatalogLegality::card_type_name(
                    cards::CardType::Creature,
                ))),
            ],
        })));
    }

    #[test]
    fn happened_provided_attack_joins_history_row_for_card() {
        let candidate = testing::play_candidate();
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let condition =
            vocabulary::card_text::happened(vocabulary::THIS.provided(vocabulary::ATTACK))
                .this_turn();
        let root = happened_holds(&condition, &candidate, &mut holds, &mut next_hold).unwrap();
        assert_eq!(root, legality::DatalogLegality::holds_head(0));
        assert_eq!(holds.len(), 1);
        assert!(holds[0].body.contains(&Literal::Pos(Atom {
            rel: legality::DatalogLegality::TURN_NUMBER,
            terms: vec![Term::Var("T")],
        })));
        assert!(holds[0].body.contains(&Literal::Pos(Atom {
            rel: legality::DatalogLegality::HAPPENED,
            terms: vec![
                Term::Var("T"),
                Term::Var("S"),
                Term::Val(Value::Sym("508.1a/attack")),
                Term::Val(Value::Sym("attacker")),
                Term::Var(legality::DatalogLegality::CARD_VAR),
            ],
        })));
    }

    #[test]
    fn happened_ever_has_no_turn_constraint() {
        let candidate = testing::play_candidate();
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let condition = rules::Condition::Happened(
            rules::EventPattern::Cast {
                caster: rules::Players::You,
            },
            vocabulary::terms::Window::Ever,
        );
        let root = happened_holds(&condition, &candidate, &mut holds, &mut next_hold).unwrap();
        assert_eq!(root, legality::DatalogLegality::holds_head(0));
        assert!(holds[0].body.contains(&Literal::Count {
            output: "N",
            body: vec![Atom {
                rel: legality::DatalogLegality::DID_CAST,
                terms: vec![
                    Term::Var("T"),
                    Term::Var("S"),
                    Term::Var("DC"),
                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
                ],
            }],
        }));
        assert!(
            !holds[0].body.iter().any(|literal| matches!(literal, Literal::Pos(atom) if atom.rel == legality::DatalogLegality::TURN_NUMBER)),
            "Ever leaves the history turn unconstrained"
        );
    }
}
