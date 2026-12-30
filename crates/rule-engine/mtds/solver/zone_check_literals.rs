use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;

use crate::datalog;
use crate::rules;

const ZONE_VARS: [&str; 4] = ["Z0", "Z1", "Z2", "Z3"];

pub fn zone_check_literals(
    definition: &rules::Condition,
    event_id: magic_vocabulary::terms::EventId,
    event_specs: usize,
    root: &rules::Condition,
) -> Result<Vec<Literal>, datalog::TranslationError> {
    fn recursion(
        current: &rules::Condition,
        conjunctive: bool,
        found: &mut Vec<(rules::ArgId, magic_vocabulary::terms::ZoneName)>,
    ) -> Result<(), ()> {
        match current {
            rules::Condition::All(children) => {
                for child in children {
                    recursion(child, conjunctive, found)?;
                }
                Ok(())
            }
            rules::Condition::Defines(named) => {
                let expanded = (*named.meaning).clone();
                recursion(&expanded, conjunctive, found)
            }
            rules::Condition::Any(children) => {
                for child in children {
                    recursion(child, false, found)?;
                }
                Ok(())
            }
            rules::Condition::Not(inner) => recursion(inner, false, found),
            rules::Condition::Of(entity, inner) => {
                let (rules::ArgRef::Arg(id), rules::Condition::ZoneIs(zone)) = (entity, &**inner)
                else {
                    return Err(());
                };
                if !conjunctive {
                    return Err(());
                }
                found.push((*id, *zone));
                Ok(())
            }
            _ => Ok(()),
        }
    }
    let mut checks: Vec<(rules::ArgId, magic_vocabulary::terms::ZoneName)> = Vec::new();
    recursion(definition, true, &mut checks)
        .map_err(|()| datalog::TranslationError::Untranslatable(root.clone()))?;
    if checks.len() > ZONE_VARS.len() || (!checks.is_empty() && event_specs != 1) {
        return Err(datalog::TranslationError::Untranslatable(root.clone()));
    }
    let mut literals = Vec::new();
    for ((arg, zone), var) in checks.iter().zip(ZONE_VARS.iter()) {
        literals.push(Literal::Pos(Atom {
            rel: datalog::Solver::HAPPENED,
            terms: vec![
                Term::Var("T"),
                Term::Var("S"),
                Term::Val(Value::Sym(*event_id)),
                Term::Val(Value::Sym(**arg)),
                Term::Var(var),
            ],
        }));
        literals.push(Literal::Pos(Atom {
            rel: datalog::Solver::ZONE_NAME,
            terms: vec![
                Term::Var(var),
                Term::Val(Value::Sym(datalog::Solver::zone_name(*zone))),
            ],
        }));
    }
    Ok(literals)
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use crate::events;
    use crate::rules;
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;
    use magic_vocabulary::logic::event::Event;

    use super::zone_check_literals;

    #[test]
    fn test_usage() {
        let root = rules::Condition::True;
        let in_exile = rules::Condition::ZoneIs(magic_vocabulary::terms::ZoneName::Exile)
            .of(events::MoveToZone::TO);
        let literals = zone_check_literals(&in_exile, events::MoveToZone::ID, 1, &root).unwrap();
        assert_eq!(
            literals,
            vec![
                Literal::Pos(Atom {
                    rel: datalog::Solver::HAPPENED,
                    terms: vec![
                        Term::Var("T"),
                        Term::Var("S"),
                        Term::Val(Value::Sym(*events::MoveToZone::ID)),
                        Term::Val(Value::Sym(*events::MoveToZone::TO)),
                        Term::Var("Z0"),
                    ],
                }),
                Literal::Pos(Atom {
                    rel: datalog::Solver::ZONE_NAME,
                    terms: vec![
                        Term::Var("Z0"),
                        Term::Val(Value::Sym(datalog::Solver::zone_name(
                            magic_vocabulary::terms::ZoneName::Exile
                        ))),
                    ],
                }),
            ]
        );
        let not_a_zone_check = rules::Condition::True.of(events::MoveToZone::TO);
        assert_eq!(
            zone_check_literals(&not_a_zone_check, events::MoveToZone::ID, 1, &root,),
            Err(datalog::TranslationError::Untranslatable(root.clone()))
        );
        assert_eq!(
            zone_check_literals(&in_exile, events::MoveToZone::ID, 2, &root,),
            Err(datalog::TranslationError::Untranslatable(root.clone()))
        );
        let died = rules::Condition::Defines(magic_vocabulary::DIE.named().unwrap());
        let literals = zone_check_literals(&died, events::MoveToZone::ID, 1, &root).unwrap();
        assert_eq!(
            literals,
            vec![
                Literal::Pos(Atom {
                    rel: datalog::Solver::HAPPENED,
                    terms: vec![
                        Term::Var("T"),
                        Term::Var("S"),
                        Term::Val(Value::Sym(*events::MoveToZone::ID)),
                        Term::Val(Value::Sym(*events::MoveToZone::TO)),
                        Term::Var("Z0"),
                    ],
                }),
                Literal::Pos(Atom {
                    rel: datalog::Solver::ZONE_NAME,
                    terms: vec![
                        Term::Var("Z0"),
                        Term::Val(Value::Sym(datalog::Solver::zone_name(
                            magic_vocabulary::terms::ZoneName::Graveyard
                        ))),
                    ],
                }),
                Literal::Pos(Atom {
                    rel: datalog::Solver::HAPPENED,
                    terms: vec![
                        Term::Var("T"),
                        Term::Var("S"),
                        Term::Val(Value::Sym(*events::MoveToZone::ID)),
                        Term::Val(Value::Sym(*events::MoveToZone::FROM)),
                        Term::Var("Z1"),
                    ],
                }),
                Literal::Pos(Atom {
                    rel: datalog::Solver::ZONE_NAME,
                    terms: vec![
                        Term::Var("Z1"),
                        Term::Val(Value::Sym(datalog::Solver::zone_name(
                            magic_vocabulary::terms::ZoneName::Battlefield
                        ))),
                    ],
                }),
            ]
        );
        let negated = !in_exile;
        assert_eq!(
            zone_check_literals(&negated, events::MoveToZone::ID, 1, &root,),
            Err(datalog::TranslationError::Untranslatable(root.clone()))
        );
    }
}
