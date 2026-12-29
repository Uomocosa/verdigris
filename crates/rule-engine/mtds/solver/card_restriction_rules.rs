use crate::rules;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::datalog;
use crate::events;

pub fn card_restriction_rules<E: Event>(
    answers: &rules::Rules,
    modifications: &rules::ModificationsCache<'_, '_, '_>,
    event: &E,
    candidate: &Atom,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    event_name: &'static str,
    rules: &mut Vec<Rule>,
    next_hold: &mut usize,
) -> Result<(), datalog::TranslationError> {
    let is_activation = E::ID == events::Activate::ID;
    for change in
        datalog::Solver::holder_changes(answers, modifications, event, rules::Target::event::<E>())
    {
        let rules::Change::Restrict { restriction, .. } = change else {
            continue;
        };
        let mut scratch = Vec::new();
        let mut scratch_next = *next_hold;
        let root = datalog::Solver::translate_holds(
            &restriction.condition.bind(event),
            card,
            holder,
            datalog::Solver::X_VAR,
            candidate,
            &mut scratch,
            &mut scratch_next,
        )?;
        bevy::log::trace!(
            target: "verdigris::601.2c/datalog",
            restriction = ?restriction.id,
            condition = ?restriction.condition,
            root = ?root,
            holds_rules = ?scratch,
            ?card,
            ?holder,
            "translated restriction condition"
        );
        rules.append(&mut scratch);
        *next_hold = scratch_next;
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
                        Term::Val(Value::Sym(event_name)),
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
                event_name,
                &mut *rules,
                &mut *next_hold,
            )?;
        }
        let mut head_terms = vec![
            Term::Val(Value::Sym(event_name)),
            Term::Var(datalog::Solver::X_VAR),
            Term::Var(datalog::Solver::Y_VAR),
        ];
        if is_activation {
            head_terms.push(Term::Var(datalog::Solver::ABILITY_VAR));
        }
        head_terms.push(Term::Val(Value::Sym(restriction.id.card)));
        rules.push(Rule {
            head: Atom {
                rel: datalog::Solver::VIOLATES,
                terms: head_terms,
            },
            body,
        });
        bevy::log::trace!(
            target: "verdigris::601.2c/datalog",
            restriction = ?restriction.id,
            violates_rule = ?rules.last(),
            "compiled restriction violates rule"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::WIND_DRAKE;

    use super::card_restriction_rules;
    use crate::testing;
    use vocabulary::logic::event::Event;

    #[test]
    fn test_usage() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WIND_DRAKE]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE).unwrap();
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.read_rules(|answers, _legal| {
            let event = events::DeclareBlocker {
                blocker: *bears,
                attacker: *drake,
                player: p2.id,
            };
            let mut added = Vec::new();
            let mut next_hold = 0;
            card_restriction_rules(
                &answers.rules,
                &rules::ModificationsCache::new(&answers.rules),
                &event,
                &testing::block_candidate(),
                &rules::ArgRef::Arg(events::DeclareBlocker::BLOCKER),
                &rules::ArgRef::Arg(events::DeclareBlocker::ATTACKER),
                *events::DeclareBlocker::ID,
                &mut added,
                &mut next_hold,
            )
            .unwrap();
            assert!(next_hold > 0);
            assert_eq!(
                added.iter().filter(|rule| *rule.head.rel == "violates").count(),
                1,
                "the drake's flying is the only card restriction on this pair"
            );
        })
        .unwrap();
    }
}
