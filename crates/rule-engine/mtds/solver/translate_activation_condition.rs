use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::terms::{ActivationLimit, PermanentActivation, Timing, Window};

use crate::datalog;
use crate::rules;

pub fn translate_activation_condition(
    condition: &rules::Condition,
    holder: &rules::ArgRef,
) -> Result<Vec<Literal>, datalog::TranslationError> {
    let positive = |relation: frogmyr::Rel, terms: Vec<Term>| {
        vec![Literal::Pos(Atom {
            rel: relation,
            terms,
        })]
    };
    let card = Term::Var(datalog::Solver::X_VAR);
    let ability = Term::Var(datalog::Solver::ABILITY_VAR);
    match condition {
        rules::Condition::ActivationIsManaAbility(_) => Ok(positive(
            datalog::Solver::ACTIVATION_IS_MANA_ABILITY,
            vec![card, ability],
        )),
        rules::Condition::ActivationTiming(_, timing) => {
            let name = match timing {
                Timing::Instant => "Instant",
                Timing::Sorcery => "Sorcery",
            };
            Ok(positive(
                datalog::Solver::ACTIVATION_TIMING,
                vec![card, ability, Term::Val(Value::Sym(name))],
            ))
        }
        rules::Condition::ActivationPermanentKind(_, kind) => {
            let name = match kind {
                PermanentActivation::Tap => "tap",
                PermanentActivation::Untap => "untap",
            };
            Ok(positive(
                datalog::Solver::ACTIVATION_PERMANENT_KIND,
                vec![card, ability, Term::Val(Value::Sym(name))],
            ))
        }
        rules::Condition::ActivationLimitIs(_, limit) => {
            let name = match limit {
                ActivationLimit::Unlimited => {
                    return Err(datalog::TranslationError::Untranslatable(condition.clone()));
                }
                ActivationLimit::OnceEachTurn => "once_each_turn",
                ActivationLimit::Once => "once",
            };
            Ok(positive(
                datalog::Solver::ACTIVATION_LIMIT,
                vec![card, ability, Term::Val(Value::Sym(name))],
            ))
        }
        rules::Condition::ActivationWasUsed(_, window) => {
            let mut body = vec![Literal::Pos(Atom {
                rel: datalog::Solver::DID_ACTIVATE,
                terms: vec![
                    Term::Var("T"),
                    Term::Var("S"),
                    card,
                    Term::Var("AP"),
                    ability,
                ],
            })];
            match window {
                Window::ThisTurn => body.push(Literal::Pos(Atom {
                    rel: datalog::Solver::TURN_NUMBER,
                    terms: vec![Term::Var("T")],
                })),
                Window::Ever => {}
                Window::ThisCombat | Window::SinceBeginningOfYourLast(_) => {
                    return Err(datalog::TranslationError::Untranslatable(condition.clone()));
                }
            }
            Ok(body)
        }
        rules::Condition::ControllerIs(reference) if reference == holder => Ok(positive(
            datalog::Solver::CONTROLLER,
            vec![card, Term::Var(datalog::Solver::Y_VAR)],
        )),
        _ => Err(datalog::TranslationError::Untranslatable(condition.clone())),
    }
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use crate::events;
    use crate::rules;
    use crate::testing::ActivateConditionRow;
    use crate::testing::EventKind;
    use crate::testing::SnapshotC;
    use crate::testing::TestResult;
    use crate::testing::datalog_derived;
    use crate::testing::sample;
    use crate::testing::snapshot_c;
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;
    use vocabulary::terms::ActivationLimit;
    use vocabulary::terms::{PermanentActivation, Timing, Window};

    use super::translate_activation_condition;

    #[test]
    fn test_usage() {
        let holder = rules::ArgRef::Arg(events::Activate::PLAYER);
        let unlimited = rules::Condition::ActivationLimitIs(
            events::Activate::ABILITY,
            ActivationLimit::Unlimited,
        );
        assert_eq!(
            translate_activation_condition(&unlimited, &holder),
            Err(datalog::TranslationError::Untranslatable(unlimited))
        );
        let foreign =
            rules::Condition::ControllerIs(rules::ArgRef::Arg(events::Activate::PERMANENT));
        assert_eq!(
            translate_activation_condition(&foreign, &holder),
            Err(datalog::TranslationError::Untranslatable(foreign))
        );
        let controller = rules::Condition::ControllerIs(holder);
        assert_eq!(
            translate_activation_condition(&controller, &holder),
            Ok(vec![Literal::Pos(Atom {
                rel: datalog::Solver::CONTROLLER,
                terms: vec![
                    Term::Var(datalog::Solver::X_VAR),
                    Term::Var(datalog::Solver::Y_VAR),
                ],
            })])
        );
    }

    #[test]
    #[rustfmt::skip]
    fn interpreters_agree_for_activate_kinds() -> TestResult {
        let SnapshotC { mut game, elves, ancestor, hateflayer, usher, hazard, bears, p1, p2 } = snapshot_c()?;
        let rows: Vec<ActivateConditionRow> = vec![
            ("ActivationIsManaAbility", rules::Condition::ActivationIsManaAbility(events::Activate::ABILITY), vec![(elves, p1.id, 1, true), (ancestor, p1.id, 1, false), (bears, p1.id, 1, false)]),
            ("ActivationTiming", rules::Condition::ActivationTiming(events::Activate::ABILITY, Timing::Sorcery), vec![(ancestor, p1.id, 1, true), (elves, p1.id, 1, false), (bears, p1.id, 1, false)]),
            ("ActivationPermanentKind", rules::Condition::ActivationPermanentKind(events::Activate::ABILITY, PermanentActivation::Untap), vec![(hateflayer, p1.id, 1, true), (ancestor, p1.id, 1, false), (elves, p1.id, 1, false)]),
            ("ActivationLimitIsOnce", rules::Condition::ActivationLimitIs(events::Activate::ABILITY, ActivationLimit::Once), vec![(hazard, p1.id, 1, true), (usher, p1.id, 1, false), (elves, p1.id, 1, false)]),
            ("ActivationLimitIsOnceEachTurn", rules::Condition::ActivationLimitIs(events::Activate::ABILITY, ActivationLimit::OnceEachTurn), vec![(usher, p1.id, 1, true), (hazard, p1.id, 1, false), (elves, p1.id, 1, false)]),
            ("ActivationWasUsedThisTurn", rules::Condition::ActivationWasUsed(events::Activate::ABILITY, Window::ThisTurn), vec![(ancestor, p1.id, 1, true), (elves, p1.id, 1, false), (bears, p1.id, 1, false)]),
            ("ActivationWasUsedEver", rules::Condition::ActivationWasUsed(events::Activate::ABILITY, Window::Ever), vec![(ancestor, p1.id, 1, true), (elves, p1.id, 1, false)]),
            ("ControllerIs", rules::Condition::ControllerIs(rules::ArgRef::Arg(events::Activate::PLAYER)), vec![(elves, p1.id, 1, true), (elves, p2.id, 1, false), (ancestor, p1.id, 1, true), (ancestor, p2.id, 1, false)]),
            ("ArgAmount", events::Activate::PERMANENT_SYMBOLS.is_amount(rules::greater_than(0)), vec![(elves, p1.id, 1, true), (elves, p1.id, 0, false), (ancestor, p1.id, 1, true)]),
        ];
        game.read_rules(|answers, _legal| {
            for (name, condition, subjects) in &rows {
                let sampled = sample(condition);
                assert_eq!(sampled.event, EventKind::Activate, "{name}: the sample for this variant must be an Activate condition");
                assert_eq!(sampled.known_gap, None, "{name}: this agree kind has no known gap");
                for (subject, holder, permanent_symbols, expected) in subjects {
                    let event = events::Activate { permanent: *subject, player: *holder, permanent_symbols: *permanent_symbols, ability: 0 };
                    let rust = answers.rules.eval(condition, &event, Some(*subject));
                    let (derived, root) = match datalog_derived::<events::Activate>(answers, &event, p1.id, condition) {
                        Ok(found) => found,
                        Err(error) => panic!("{name}: datalog translation failed: {error:?}"),
                    };
                    let in_datalog = derived.contains(&root.rel, &[Value::Entity(subject.to_bits()), Value::Entity(holder.to_bits())]);
                    assert_eq!(rust, in_datalog, "{name}: Rust and Datalog disagree for subject {subject:?} holder {holder:?} permanent_symbols {permanent_symbols:?}");
                    assert_eq!(rust, *expected, "{name}: unexpected value for subject {subject:?} holder {holder:?} permanent_symbols {permanent_symbols:?}");
                }
            }
        }).unwrap();
        Ok(())
    }

    #[test]
    #[rustfmt::skip]
    fn controller_is_on_activate() -> TestResult {
        let SnapshotC { mut game, hateflayer, p1, .. } = snapshot_c()?;
        let condition = rules::Condition::ControllerIs(rules::ArgRef::Arg(events::Activate::PLAYER));
        let sampled = sample(&condition);
        assert_eq!(sampled.event, EventKind::Activate);
        game.read_rules(|answers, _legal| {
            let event = events::Activate { permanent: hateflayer, player: p1.id, permanent_symbols: 1, ability: 0 };
            let rust = answers.rules.eval(&condition, &event, Some(hateflayer));
            let (derived, root) = match datalog_derived::<events::Activate>(answers, &event, p1.id, &condition) {
                Ok(found) => found,
                Err(error) => panic!("ControllerIs: datalog translation failed: {error:?}"),
            };
            let in_datalog = derived.contains(&root.rel, &[Value::Entity(hateflayer.to_bits()), Value::Entity(p1.id.to_bits())]);
            assert_eq!(rust, in_datalog, "ControllerIs: Rust and Datalog disagree for hateflayer holder {:?}", p1.id);
            assert!(rust, "ControllerIs: unexpected value for hateflayer holder {:?}", p1.id);
        }).unwrap();
        Ok(())
    }
}
