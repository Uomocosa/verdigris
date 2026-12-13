use crate::rules;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::events;
use crate::legality;

pub fn card_restriction_rules<E: Event>(
    answers: &rules::Rules,
    event: &E,
    candidate: &Atom,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    event_name: &'static str,
    rules: &mut Vec<Rule>,
    next_hold: &mut usize,
) -> Result<(), legality::TranslationError> {
    let is_activation = E::ID == events::Activate::ID;
    for change in
        legality::DatalogLegality::holder_changes(answers, event, rules::Target::event::<E>())
    {
        let rules::Change::Restrict { restriction, .. } = change else {
            continue;
        };
        let mut scratch = Vec::new();
        let mut scratch_next = *next_hold;
        let root = legality::DatalogLegality::translate_holds(
            &restriction.condition.bind(event),
            card,
            holder,
            legality::DatalogLegality::CARD_VAR,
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
                        Term::Val(Value::Sym(event_name)),
                        Term::Var(legality::DatalogLegality::CARD_VAR),
                        Term::Var(legality::DatalogLegality::PLAYER_VAR),
                        Term::Val(Value::Sym(restriction.id.card)),
                    ]
                },
            }));
            legality::DatalogLegality::waiver_rules(
                answers,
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
            Term::Var(legality::DatalogLegality::CARD_VAR),
            Term::Var(legality::DatalogLegality::PLAYER_VAR),
        ];
        if is_activation {
            head_terms.push(Term::Var(legality::DatalogLegality::ABILITY_VAR));
        }
        head_terms.push(Term::Val(Value::Sym(restriction.id.card)));
        rules.push(Rule {
            head: Atom {
                rel: legality::DatalogLegality::VIOLATES,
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
                answers,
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
