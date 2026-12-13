use bevy::prelude::Entity;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::events;
use crate::legality;
use crate::rules;

pub fn compile_card_restrictions<E: Event>(
    answers: &rules::Rules,
    source: Entity,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    candidate: &Atom,
    compiled: &mut Vec<Rule>,
    next_hold: &mut usize,
    inputs: &mut Vec<(rules::Target, rules::Change)>,
    restriction_ids: &mut Vec<rules::RestrictionId>,
) -> Result<(), legality::TranslationError> {
    let is_activation = E::ID == events::Activate::ID;
    for change in answers.changes(source, rules::Target::event::<E>()) {
        let rules::Change::Restrict {
            holder: change_holder,
            restriction,
        } = change.clone()
        else {
            continue;
        };
        let Some(scope) = legality::DatalogLegality::source_scope(card, holder, &change_holder)
        else {
            continue;
        };
        let mut scratch = Vec::new();
        let mut scratch_next = *next_hold;
        let root = legality::DatalogLegality::translate_holds(
            &legality::DatalogLegality::bind_legality_shape(&restriction.condition),
            card,
            holder,
            legality::DatalogLegality::CARD_VAR,
            candidate,
            &mut scratch,
            &mut scratch_next,
        )?;
        for rule in &mut scratch {
            legality::DatalogLegality::scope_rule(rule, scope, source);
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
                    legality::DatalogLegality::WAIVED_ACTIVATE
                } else {
                    legality::DatalogLegality::WAIVED
                },
                terms: if is_activation {
                    vec![
                        Term::Var(legality::DatalogLegality::CARD_VAR),
                        Term::Var(legality::DatalogLegality::PLAYER_VAR),
                        Term::Var(legality::DatalogLegality::ABILITY_VAR),
                        Term::Val(Value::Sym(restriction.id.card)),
                    ]
                } else {
                    vec![
                        Term::Val(Value::Sym(*E::ID)),
                        Term::Var(legality::DatalogLegality::CARD_VAR),
                        Term::Var(legality::DatalogLegality::PLAYER_VAR),
                        Term::Val(Value::Sym(restriction.id.card)),
                    ]
                },
            }));
        }
        let mut head_terms = vec![
            Term::Val(Value::Sym(*E::ID)),
            Term::Var(legality::DatalogLegality::CARD_VAR),
            Term::Var(legality::DatalogLegality::PLAYER_VAR),
        ];
        if is_activation {
            head_terms.push(Term::Var(legality::DatalogLegality::ABILITY_VAR));
        }
        head_terms.push(Term::Val(Value::Sym(restriction.id.card)));
        compiled.push({
            let mut rule = Rule {
                head: Atom {
                    rel: legality::DatalogLegality::VIOLATES,
                    terms: head_terms,
                },
                body,
            };
            legality::DatalogLegality::scope_rule(&mut rule, scope, source);
            rule
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::events;
    use crate::legality;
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
            let candidate = legality::DatalogLegality::candidate_for::<events::DeclareBlocker>();
            let refs = legality::DatalogLegality::event_refs::<events::DeclareBlocker>();
            assert!(refs.is_some());
            let (card, holder) = refs.unwrap();
            let mut compiled = Vec::new();
            let mut next_hold: usize = 0;
            let mut inputs = Vec::new();
            let mut restriction_ids = Vec::new();
            compile_card_restrictions::<events::DeclareBlocker>(
                answers,
                *drake,
                &card,
                &holder,
                &candidate.head,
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
