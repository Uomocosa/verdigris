use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::datalog;
use crate::events;
use crate::rules;

pub fn happened_holds(
    condition: &rules::Condition,
    subject: &'static str,
    candidate: &Atom,
    holds: &mut Vec<Rule>,
    next_hold: &mut usize,
) -> Result<Atom, datalog::TranslationError> {
    let (pattern, in_current_turn) = match condition {
        rules::Condition::Happened(pattern, rules::Window::ThisTurn) => (pattern, true),
        rules::Condition::Happened(pattern, rules::Window::Ever) => (pattern, false),
        #[rustfmt::skip]
        rules::Condition::Happened(_, rules::Window::SinceBeginningOfYourLast(_) | rules::Window::ThisCombat) => {
            return Err(datalog::TranslationError::Untranslatable(
                condition.clone(),
            ));
        }
        other => {
            return Err(datalog::TranslationError::Untranslatable(other.clone()));
        }
    };
    let head = datalog::Solver::holds_head(*next_hold);
    *next_hold = next_hold.saturating_add(1);
    let vars = |n: &[&'static str]| n.iter().map(|name| Term::Var(name)).collect::<Vec<_>>();
    let mut body = vec![Literal::Pos(candidate.clone())];
    if in_current_turn {
        body.push(Literal::Pos(Atom {
            rel: datalog::Solver::TURN_NUMBER,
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
    let died_subject = datalog::Solver::died_subject_of(inner);
    let cast_caster = datalog::Solver::cast_caster_of(inner);
    if let Some(subject_condition) = &died_subject {
        body.push(Literal::Pos(Atom {
            rel: datalog::Solver::DID_PUT_INTO_GRAVEYARD,
            terms: vars(&["T", "S", "O", "DC"]),
        }));
        body.push(Literal::Pos(Atom {
            rel: datalog::Solver::WAS,
            terms: vec![
                Term::Var("S"),
                Term::Var("O"),
                Term::Val(Value::Sym("Zone")),
                Term::Val(Value::Sym("Battlefield")),
            ],
        }));
        let checks: Vec<rules::Condition> = match subject_condition {
            rules::Condition::All(children) => children.clone(),
            single => vec![single.clone()],
        };
        for check in &checks {
            let Some(literals) = datalog::Solver::translate_subject_condition(check, None, "O")?
            else {
                return Err(datalog::TranslationError::Untranslatable(condition.clone()));
            };
            body.extend(literals);
        }
    } else if cast_caster.is_some() {
        body.extend(datalog::Solver::happened_cast_count(
            condition,
            &comparison,
            candidate_is_cast,
        )?);
    } else {
        match inner {
            rules::EventPattern::Provided(provided) => {
                return datalog::Solver::happened_provided_holds(
                    condition,
                    provided,
                    &comparison,
                    subject,
                    candidate,
                    &body,
                    &head,
                    holds,
                );
            }
            rules::EventPattern::Count { .. }
            | rules::EventPattern::Never
            | rules::EventPattern::Died { .. }
            | rules::EventPattern::Cast { .. } => {
                return Err(datalog::TranslationError::Untranslatable(condition.clone()));
            }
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
    use crate::datalog;
    use crate::effects;
    use crate::events;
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
        let condition = rules::Condition::Happened(
            rules::EventPattern::Count {
                of: Box::new(rules::EventPattern::Cast { caster: PLAYER }),
                comparison: rules::Comparison::OrMore(2),
            },
            rules::Window::ThisTurn,
        );
        let root = happened_holds(
            &condition,
            datalog::Solver::X_VAR,
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(root, datalog::Solver::holds_head(0));
        assert_eq!(next_hold, 1);
        assert_eq!(holds.len(), 1);
        let count = Literal::Count {
            output: "N",
            body: vec![Atom {
                rel: datalog::Solver::DID_CAST,
                terms: vec![
                    Term::Var("T"),
                    Term::Var("S"),
                    Term::Var("DC"),
                    Term::Var(datalog::Solver::Y_VAR),
                ],
            }],
        };
        assert!(
            holds[0].body.contains(&count),
            "the cast count reads did_cast for the holder"
        );
        assert!(holds[0].body.contains(&Literal::Pos(Atom {
            rel: datalog::Solver::TURN_NUMBER,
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
        let candidate = datalog::Solver::candidate_for::<events::Cast>()[0].head.clone();
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let condition = rules::Condition::Happened(
            rules::EventPattern::Count {
                of: Box::new(rules::EventPattern::Cast { caster: PLAYER }),
                comparison: rules::Comparison::OrMore(2),
            },
            rules::Window::ThisTurn,
        );
        happened_holds(
            &condition,
            datalog::Solver::X_VAR,
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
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
        let condition = rules::Condition::from(
            rules::happened(effects::creature().provided(vocabulary::DIE))
                .within(rules::Window::ThisTurn),
        );
        let root = happened_holds(
            &condition,
            datalog::Solver::X_VAR,
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(root, datalog::Solver::holds_head(0));
        assert_eq!(holds.len(), 1);
        assert!(holds[0].body.contains(&Literal::Pos(Atom {
            rel: datalog::Solver::DID_PUT_INTO_GRAVEYARD,
            terms: vec![
                Term::Var("T"),
                Term::Var("S"),
                Term::Var("O"),
                Term::Var("DC"),
            ],
        })));
        assert!(holds[0].body.contains(&Literal::Pos(Atom {
            rel: datalog::Solver::WAS,
            terms: vec![
                Term::Var("S"),
                Term::Var("O"),
                Term::Val(Value::Sym("Zone")),
                Term::Val(Value::Sym("Battlefield")),
            ],
        })));
        assert!(holds[0].body.contains(&Literal::Pos(Atom {
            rel: datalog::Solver::CONSIDERED_CARD_TYPE,
            terms: vec![
                Term::Var("O"),
                Term::Val(Value::Sym(datalog::Solver::card_type_name(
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
        let condition = vocabulary::logic::Condition::from(
            vocabulary::card_text::happened(vocabulary::THIS.provided(vocabulary::ATTACK))
                .within(rules::Window::ThisTurn),
        );
        let root = happened_holds(
            &condition,
            datalog::Solver::X_VAR,
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(root, datalog::Solver::holds_head(0));
        assert_eq!(holds.len(), 1);
        assert!(holds[0].body.contains(&Literal::Pos(Atom {
            rel: datalog::Solver::TURN_NUMBER,
            terms: vec![Term::Var("T")],
        })));
        assert!(holds[0].body.contains(&Literal::Pos(Atom {
            rel: datalog::Solver::HAPPENED,
            terms: vec![
                Term::Var("T"),
                Term::Var("S"),
                Term::Val(Value::Sym("508.1a/attack")),
                Term::Val(Value::Sym("attacker")),
                Term::Var(datalog::Solver::X_VAR),
            ],
        })));
    }

    #[test]
    #[ignore = "known bug: PLAYER.provided(..) in happened(..) is Untranslatable in the solver because translate_subject_condition has no IsOneOfThesePlayers arm; expected: it translates with the player fact, as the old bare player().provided(..) did; fix: add that arm to translate_subject_condition"]
    fn happened_player_provided_lose_life_translates() {
        let candidate = testing::play_candidate();
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let condition = rules::Condition::from(
            rules::happened(PLAYER.provided(vocabulary::LOSE_LIFE)).within(rules::Window::ThisTurn),
        );
        let root = happened_holds(
            &condition,
            datalog::Solver::X_VAR,
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(root, datalog::Solver::holds_head(0));
        assert_eq!(holds.len(), 1);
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
        let root = happened_holds(
            &condition,
            datalog::Solver::X_VAR,
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(root, datalog::Solver::holds_head(0));
        assert!(holds[0].body.contains(&Literal::Count {
            output: "N",
            body: vec![Atom {
                rel: datalog::Solver::DID_CAST,
                terms: vec![
                    Term::Var("T"),
                    Term::Var("S"),
                    Term::Var("DC"),
                    Term::Var(datalog::Solver::Y_VAR),
                ],
            }],
        }));
        assert!(
            !holds[0].body.iter().any(|literal| matches!(literal, Literal::Pos(atom) if atom.rel == datalog::Solver::TURN_NUMBER)),
            "Ever leaves the history turn unconstrained"
        );
    }
}
