use crate::events;
use crate::legality;
use crate::rules;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

pub fn registry_rules<E: Event>(
    answers: &rules::Rules,
    event: &E,
    candidate: &Atom,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    program_rules: &mut Vec<Rule>,
    next_hold: &mut usize,
) -> Result<bool, legality::TranslationError> {
    if E::ID == events::Activate::ID
        || E::ID == events::Attack::ID
        || E::ID == events::Play::ID
        || E::ID == events::Cast::ID
        || E::ID == events::DeclareBlocker::ID
        || E::ID == events::AssignCombatDamage::ID
    {
        let is_activation = E::ID == events::Activate::ID;
        for restriction in legality::DatalogLegality::restrictions_for::<E>() {
            let mut scratch = Vec::new();
            let mut scratch_next = *next_hold;
            #[rustfmt::skip]
            let shape = if is_activation { restriction.condition.clone() } else { restriction.condition.bind(event) };
            let root = legality::DatalogLegality::translate_holds(
                &shape,
                card,
                holder,
                legality::DatalogLegality::CARD_VAR,
                candidate,
                &mut scratch,
                &mut scratch_next,
            )?;
            program_rules.append(&mut scratch);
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
                            Term::Val(Value::Sym(*E::ID)),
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
                    *E::ID,
                    program_rules,
                    next_hold,
                )?;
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
            program_rules.push(Rule {
                head: Atom {
                    rel: legality::DatalogLegality::VIOLATES,
                    terms: head_terms,
                },
                body,
            });
        }
        return Ok(true);
    }
    let base = legality::DatalogLegality::registry_base::<E>();
    if base.is_empty() {
        return Ok(false);
    }
    program_rules.extend(base);
    for restriction in legality::DatalogLegality::restrictions_for::<E>() {
        if !restriction.unwaivable {
            legality::DatalogLegality::waiver_rules(
                answers,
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
    use crate::events;
    use crate::legality;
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
                    Term::Var(legality::DatalogLegality::CARD_VAR),
                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
                ],
            };
            let mut added = Vec::new();
            let mut next_hold = 0;
            assert!(
                registry_rules(
                    answers,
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
