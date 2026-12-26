use bevy::prelude::Entity;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::datalog;
use crate::effects;
use crate::events;
use crate::rules;

pub fn compile_card_restrictions<E: Event>(
    answers: &rules::Rules,
    source: Entity,
    modifications: &[effects::Modification],
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    candidate: &Atom,
    compiled: &mut Vec<Rule>,
    next_hold: &mut usize,
    inputs: &mut Vec<(rules::Target, rules::Change)>,
    restriction_ids: &mut Vec<rules::RestrictionId>,
) -> Result<(), datalog::TranslationError> {
    let is_activation = E::ID == events::Activate::ID;
    for change in answers.changes_among(source, modifications, rules::Target::event::<E>()) {
        let rules::Change::Restrict {
            holder: change_holder,
            restriction,
        } = change.clone()
        else {
            continue;
        };
        if *E::ID == *events::Cast::ID
            && change_holder == events::Cast::SPELL.into()
            && answers
                .definitions
                .get(source)
                .is_ok_and(vocabulary::logic::CardDefinition::is_split)
        {
            continue;
        }
        let Some(scope) = datalog::Solver::source_scope(card, holder, &change_holder) else {
            continue;
        };
        let mut scratch = Vec::new();
        let mut scratch_next = *next_hold;
        let root = datalog::Solver::translate_holds(
            &datalog::Solver::bind_legality_shape(&restriction.condition),
            card,
            holder,
            datalog::Solver::X_VAR,
            candidate,
            &mut scratch,
            &mut scratch_next,
        )?;
        for rule in &mut scratch {
            datalog::Solver::scope_rule(rule, scope, source);
        }
        compiled.append(&mut scratch);
        *next_hold = scratch_next;
        inputs.push((rules::Target::event::<E>(), change));
        if !restriction.unwaivable {
            restriction_ids.push(restriction.id);
        }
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
        compiled.push({
            let mut rule = Rule {
                head: Atom {
                    rel: datalog::Solver::VIOLATES,
                    terms: head_terms,
                },
                body,
            };
            datalog::Solver::scope_rule(&mut rule, scope, source);
            rule
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::datalog;
    use crate::datalog::traits::datalog_event::DatalogEvent;
    use crate::events;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use crate::testing::WIND_DRAKE;

    use super::compile_card_restrictions;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([WIND_DRAKE]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE).unwrap();
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let candidate =
                datalog::Solver::candidate_for::<events::DeclareBlocker>()[0].head.clone();
            let (card, holder) = (events::DeclareBlocker::X.arg, events::DeclareBlocker::Y.arg);
            let mut compiled = Vec::new();
            let mut next_hold: usize = 0;
            let mut inputs = Vec::new();
            let mut restriction_ids = Vec::new();
            compile_card_restrictions::<events::DeclareBlocker>(
                &answers.rules,
                *drake,
                &answers.rules.mods(*drake),
                &card,
                &holder,
                &candidate,
                &mut compiled,
                &mut next_hold,
                &mut inputs,
                &mut restriction_ids,
            )
            .unwrap();
            assert!(
                compiled.iter().any(|rule| *rule.head.rel == "violates"),
                "the drake's flying is the only card restriction on this pair"
            );
            assert!(next_hold > 0);
            assert_eq!(inputs.len(), restriction_ids.len());
        })
        .unwrap();
        Ok(())
    }
}
