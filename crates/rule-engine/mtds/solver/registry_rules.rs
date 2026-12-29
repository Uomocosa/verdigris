use crate::datalog;
use crate::datalog::traits::datalog_event::DatalogEvent;
use crate::events;
use crate::rules;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

pub fn registry_rules<E: DatalogEvent>(
    modifications: &rules::ModificationsCache<'_, '_, '_>,
    event: &E,
    candidate: &Atom,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    program_rules: &mut Vec<Rule>,
    next_hold: &mut usize,
) -> Result<bool, datalog::TranslationError> {
    if E::ID == events::Activate::ID
        || E::ID == events::Attack::ID
        || E::ID == events::Play::ID
        || E::ID == events::Cast::ID
        || E::ID == events::DeclareBlocker::ID
        || E::ID == events::AssignCombatDamage::ID
    {
        let is_activation = E::ID == events::Activate::ID;
        let (compiled, base_next) = datalog::Solver::compile_base_restrictions::<E>(
            event,
            candidate,
            card,
            holder,
            is_activation,
        )?;
        let mut waiver_next = base_next;
        for (restriction, mut scratch, root) in compiled {
            program_rules.append(&mut scratch);
            let mut body = vec![Literal::Pos(candidate.clone()), Literal::Neg(root)];
            if !restriction.unwaivable {
                body.push(Literal::Neg(Atom {
                    rel: if is_activation {
                        datalog::Solver::WAIVED_ACTIVATE
                    } else {
                        datalog::Solver::WAIVED
                    },
                    terms: if is_activation {
                        vec![
                            Term::Var(datalog::Solver::X_VAR),
                            Term::Var(datalog::Solver::Y_VAR),
                            Term::Var(datalog::Solver::ABILITY_VAR),
                            Term::Val(Value::Sym(restriction.id.card)),
                        ]
                    } else {
                        vec![
                            Term::Val(Value::Sym(*E::ID)),
                            Term::Var(datalog::Solver::X_VAR),
                            Term::Var(datalog::Solver::Y_VAR),
                            Term::Val(Value::Sym(restriction.id.card)),
                        ]
                    },
                }));
                datalog::Solver::waiver_rules(
                    modifications,
                    event,
                    restriction.id,
                    candidate,
                    card,
                    holder,
                    *E::ID,
                    program_rules,
                    &mut waiver_next,
                )?;
            }
            let mut head_terms = vec![
                Term::Val(Value::Sym(*E::ID)),
                Term::Var(datalog::Solver::X_VAR),
                Term::Var(datalog::Solver::Y_VAR),
            ];
            if is_activation {
                head_terms.push(Term::Var(datalog::Solver::ABILITY_VAR));
            }
            head_terms.push(Term::Val(Value::Sym(restriction.id.card)));
            program_rules.push(Rule {
                head: Atom {
                    rel: datalog::Solver::VIOLATES,
                    terms: head_terms,
                },
                body,
            });
        }
        *next_hold = waiver_next;
        return Ok(true);
    }
    let base = datalog::Solver::registry_base::<E>();
    if base.is_empty() {
        return Ok(false);
    }
    program_rules.extend(base);
    *next_hold = (*next_hold).max(datalog::Solver::holds_ceiling(program_rules));
    for restriction in rules::Rules::base_restrictions::<E>() {
        if !restriction.unwaivable {
            datalog::Solver::waiver_rules(
                modifications,
                event,
                restriction.id,
                candidate,
                card,
                holder,
                *E::ID,
                program_rules,
                next_hold,
            )?;
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::datalog;
    use crate::events;
    use crate::players;
    use crate::rules;
    use crate::testing::FOREST;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use frogmyr::Atom;
    use frogmyr::Rel;
    use frogmyr::Term;

    use super::registry_rules;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.read_rules(|answers, _legal| {
            let event = events::Play {
                card: *forest,
                player: players::PlayerId(*p1),
            };
            let candidate = Atom {
                rel: Rel("candidate"),
                terms: vec![
                    Term::Var(datalog::Solver::X_VAR),
                    Term::Var(datalog::Solver::Y_VAR),
                ],
            };
            let mut added = Vec::new();
            let mut next_hold = 0;
            assert!(
                registry_rules(
                    &rules::ModificationsCache::new(&answers.rules),
                    &event,
                    &candidate,
                    &rules::ArgRef::Arg(events::Play::CARD),
                    &rules::ArgRef::Arg(events::Play::PLAYER),
                    &mut added,
                    &mut next_hold,
                )
                .unwrap()
            );
            assert_eq!(
                added.iter().filter(|rule| *rule.head.rel == "violates").count(),
                8,
                "one translated violates rule per Play restriction"
            );
            assert!(
                added.iter().any(|rule| rule.head.rel.starts_with("holds_")),
                "translated base restrictions produce holds rules"
            );
        })
        .unwrap();
    }
}
