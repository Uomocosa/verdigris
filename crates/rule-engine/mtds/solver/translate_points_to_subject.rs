use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;

use crate::cards;
use crate::datalog;
use crate::rules;

pub fn translate_points_to_subject(
    condition: &rules::Condition,
    holder: Option<rules::ArgRef>,
    subject: &'static str,
) -> Option<Vec<Literal>> {
    let rules::Condition::PointsTo(component, reference) = condition else {
        return None;
    };
    if *component == rules::ComponentRef::relation::<cards::Controller>()
        && matches!(reference, rules::ArgRef::Arg(_))
        && holder.is_none_or(|held| *reference != held)
    {
        return Some(vec![Literal::Pos(Atom {
            rel: datalog::Solver::YOU_CONTROL,
            terms: vec![Term::Var(subject)],
        })]);
    }
    let held = holder?;
    if *component == rules::ComponentRef::relation::<cards::Controller>()
        && let rules::ArgRef::ControllerOf(id) = reference
        && rules::ArgRef::Arg(*id) == held
    {
        let mut joined = vec![Literal::Pos(Atom {
            rel: datalog::Solver::CONTROLLER,
            terms: vec![Term::Var(subject), Term::Var("W")],
        })];
        joined.push(Literal::Pos(Atom {
            rel: datalog::Solver::CONTROLLER,
            terms: vec![Term::Var(datalog::Solver::Y_VAR), Term::Var("W")],
        }));
        return Some(joined);
    }
    if *component == rules::ComponentRef::relation::<cards::Owner>()
        && let rules::ArgRef::OwnerOf(id) = reference
        && rules::ArgRef::Arg(*id) == held
    {
        let mut joined = vec![Literal::Pos(Atom {
            rel: datalog::Solver::OWNER,
            terms: vec![Term::Var(subject), Term::Var("W")],
        })];
        joined.push(Literal::Pos(Atom {
            rel: datalog::Solver::OWNER,
            terms: vec![Term::Var(datalog::Solver::Y_VAR), Term::Var("W")],
        }));
        return Some(joined);
    }
    if *component == rules::ComponentRef::relation::<cards::Blocking>() && *reference == held {
        return Some(vec![Literal::Pos(Atom {
            rel: datalog::Solver::BLOCKING,
            terms: vec![Term::Var(subject), Term::Var(datalog::Solver::Y_VAR)],
        })]);
    }
    None
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::datalog;
    use crate::events;
    use crate::rules;
    use crate::testing::SnapshotCombat;
    use crate::testing::TestResult;
    use crate::testing::datalog_derived;
    use crate::testing::snapshot_combat;
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    use super::translate_points_to_subject;

    #[test]
    fn test_usage() {
        let holder = Some(rules::ArgRef::Arg(events::BecomeTarget::TARGETED_BY));
        let controller = events::BecomeTarget::TARGETED_BY.controller();
        assert_eq!(
            translate_points_to_subject(
                &rules::points_to::<cards::Controller>(controller),
                holder,
                datalog::Solver::X_VAR
            ),
            Some(vec![
                Literal::Pos(Atom {
                    rel: datalog::Solver::CONTROLLER,
                    terms: vec![Term::Var(datalog::Solver::X_VAR), Term::Var("W"),],
                }),
                Literal::Pos(Atom {
                    rel: datalog::Solver::CONTROLLER,
                    terms: vec![Term::Var(datalog::Solver::Y_VAR), Term::Var("W"),],
                }),
            ])
        );
        assert_eq!(
            translate_points_to_subject(
                &rules::points_to::<cards::Controller>(controller),
                None,
                datalog::Solver::X_VAR
            ),
            None
        );
    }

    #[test]
    fn controller_of_an_event_player_is_the_viewer_fact() {
        let holder = Some(rules::ArgRef::Arg(events::Attack::ATTACKER));
        assert_eq!(
            translate_points_to_subject(
                &rules::points_to::<cards::Controller>(events::Attack::PLAYER),
                holder,
                datalog::Solver::X_VAR
            ),
            Some(vec![Literal::Pos(Atom {
                rel: datalog::Solver::YOU_CONTROL,
                terms: vec![Term::Var(datalog::Solver::X_VAR)],
            })])
        );
    }

    #[test]
    fn blocking_against_the_holder_points_at_the_holder() {
        let holder = Some(rules::ArgRef::Arg(events::AssignCombatDamage::SOURCE));
        let blocking = rules::points_to::<cards::Blocking>(events::AssignCombatDamage::SOURCE);
        assert_eq!(
            translate_points_to_subject(&blocking, holder, datalog::Solver::X_VAR),
            Some(vec![Literal::Pos(Atom {
                rel: datalog::Solver::BLOCKING,
                terms: vec![
                    Term::Var(datalog::Solver::X_VAR),
                    Term::Var(datalog::Solver::Y_VAR),
                ],
            })])
        );
        let foreign = rules::points_to::<cards::Blocking>(events::AssignCombatDamage::TARGET);
        assert_eq!(
            translate_points_to_subject(&foreign, holder, datalog::Solver::X_VAR),
            None
        );
        assert_eq!(
            translate_points_to_subject(&blocking, None, datalog::Solver::X_VAR),
            None
        );
        assert_eq!(
            translate_points_to_subject(&rules::Condition::True, holder, datalog::Solver::X_VAR),
            None
        );
    }

    #[test]
    #[rustfmt::skip]
    fn interpreters_agree_on_blocking_for_assign_combat_damage() -> TestResult {
        let SnapshotCombat { mut game, rats, blocker, bystander, p1, .. } = snapshot_combat()?;
        let condition = rules::points_to::<cards::Blocking>(events::AssignCombatDamage::SOURCE).of(events::AssignCombatDamage::TARGET);
        game.read_rules(|answers, _legal| {
            for (target, expected) in [(blocker, true), (bystander, false)] {
                let event = events::AssignCombatDamage { target, source: rats, amount: 1 };
                let rust = answers.rules.eval(&condition, &event, Some(target));
                let (derived, root) = match datalog_derived::<events::AssignCombatDamage>(answers, &event, p1.id, &condition) {
                    Ok(found) => found,
                    Err(error) => panic!("Blocking: datalog translation failed: {error:?}"),
                };
                let in_datalog = derived.contains(&root.rel, &[Value::Entity(target.to_bits()), Value::Entity(rats.to_bits())]);
                assert_eq!(rust, in_datalog, "Blocking: Rust and Datalog disagree for target {target:?}");
                assert_eq!(rust, expected, "Blocking: unexpected value for target {target:?}");
            }
        }).unwrap();
        Ok(())
    }

    #[test]
    fn owner_of_the_holder_joins_on_the_owner() {
        let holder = Some(rules::ArgRef::Arg(events::AbilityContext::SPELL_OR_ABILITY));
        assert_eq!(
            translate_points_to_subject(
                &rules::points_to::<cards::Owner>(rules::ArgRef::OwnerOf(
                    events::AbilityContext::SPELL_OR_ABILITY
                )),
                holder,
                datalog::Solver::X_VAR
            ),
            Some(vec![
                Literal::Pos(Atom {
                    rel: datalog::Solver::OWNER,
                    terms: vec![Term::Var(datalog::Solver::X_VAR), Term::Var("W"),],
                }),
                Literal::Pos(Atom {
                    rel: datalog::Solver::OWNER,
                    terms: vec![Term::Var(datalog::Solver::Y_VAR), Term::Var("W"),],
                }),
            ])
        );
        assert_eq!(
            translate_points_to_subject(
                &rules::points_to::<cards::Owner>(rules::ArgRef::OwnerOf(
                    events::AbilityContext::SPELL_OR_ABILITY
                )),
                None,
                datalog::Solver::X_VAR
            ),
            None,
            "702.140a: same owner as the holder needs the holder to join against"
        );
    }
}
