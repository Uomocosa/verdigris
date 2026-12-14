use crate::rules;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;

use crate::legality;

pub fn translate_holds(
    condition: &rules::Condition,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    subject: &'static str,
    candidate: &Atom,
    holds: &mut Vec<Rule>,
    next_hold: &mut usize,
) -> Result<Atom, legality::TranslationError> {
    use crate::legality::DatalogLegality as L;

    fn recursion(
        condition: &rules::Condition,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        subject: &'static str,
        candidate: &Atom,
        holds: &mut Vec<Rule>,
        next_hold: &mut usize,
    ) -> Result<Atom, legality::TranslationError> {
        let holds_head_for = |next: &mut usize| {
            let atom = L::holds_head(*next);
            *next = next.saturating_add(1);
            if subject != L::SOURCE_VAR {
                return atom;
            }
            let terms = [L::CARD_VAR, L::PLAYER_VAR, L::SOURCE_VAR];
            Atom {
                rel: atom.rel,
                terms: terms.into_iter().map(Term::Var).collect(),
            }
        };
        match condition {
            rules::Condition::All(children) => {
                let head = holds_head_for(next_hold);
                let mut body = vec![Literal::Pos(candidate.clone())];
                for child in children {
                    body.push(Literal::Pos(recursion(
                        child, card, holder, subject, candidate, holds, next_hold,
                    )?));
                }
                holds.push(Rule {
                    head: head.clone(),
                    body,
                });
                bevy::log::trace!(target: "verdigris::datalog/holds", arm = "All", head = ?head, "holds arm");
                Ok(head)
            }
            rules::Condition::Any(children) if *condition != rules::main_phase() => {
                let head = holds_head_for(next_hold);
                for child in children {
                    let child_head =
                        recursion(child, card, holder, subject, candidate, holds, next_hold)?;
                    holds.push(Rule {
                        head: head.clone(),
                        body: vec![Literal::Pos(candidate.clone()), Literal::Pos(child_head)],
                    });
                }
                Ok(head)
            }
            rules::Condition::Not(inner) => {
                let head = holds_head_for(next_hold);
                let child_head =
                    recursion(inner, card, holder, subject, candidate, holds, next_hold)?;
                holds.push(Rule {
                    head: head.clone(),
                    body: vec![Literal::Pos(candidate.clone()), Literal::Neg(child_head)],
                });
                Ok(head)
            }
            rules::Condition::Of(entity, inner) if *entity == *card || *entity == *holder => {
                let subject = if *entity == *card {
                    L::CARD_VAR
                } else {
                    L::PLAYER_VAR
                };
                recursion(inner, card, holder, subject, candidate, holds, next_hold)
            }
            rules::Condition::Of(rules::ArgRef::SourceOf(id), inner)
                if rules::ArgRef::Arg(*id) == *holder =>
            {
                bevy::log::trace!(target: "verdigris::datalog/holds", arm = "SourceOf", arg = ?id, ?holder, "holds arm");
                L::translate_source_holds(inner, card, holder, candidate, holds, next_hold)
            }
            rules::Condition::CountOf(filter, comparison) if comparison.fixed().is_some() => {
                L::count_holds(
                    filter, comparison, card, holder, candidate, holds, next_hold,
                )
            }
            rules::Condition::Happened(..) => {
                L::happened_holds(condition, candidate, holds, next_hold)
            }
            _ => {
                let head = holds_head_for(next_hold);
                let mut body = vec![Literal::Pos(candidate.clone())];
                body.extend(L::translate_condition(condition, card, holder, subject)?);
                holds.push(Rule {
                    head: head.clone(),
                    body,
                });
                bevy::log::trace!(target: "verdigris::datalog/holds", arm = "fallback", ?condition, ?subject, "holds arm");
                Ok(head)
            }
        }
    }
    recursion(
        condition, card, holder, subject, candidate, holds, next_hold,
    )
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD as ZONE_GRAVEYARD;
    use crate::cards;
    use crate::events;
    use crate::keywords;
    use crate::legality;
    use crate::legality::relations::__frogmyr_relation_active;
    use crate::legality::relations::__frogmyr_relation_candidate;
    use crate::legality::relations::__frogmyr_relation_controller;
    use crate::legality::relations::__frogmyr_relation_has;
    use crate::legality::relations::__frogmyr_relation_holds_0;
    use crate::legality::relations::__frogmyr_relation_in_zone;
    use crate::legality::relations::__frogmyr_relation_main_step;
    use crate::legality::relations::__frogmyr_relation_owner;
    use crate::legality::relations::__frogmyr_relation_step;
    use crate::rules;
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;
    use frogmyr::rules;

    use super::translate_holds;
    use crate::testing;

    const CARD: rules::ArgRef = rules::ArgRef::Arg(events::Play::CARD);
    const HOLDER: rules::ArgRef = rules::ArgRef::Arg(events::Play::PLAYER);
    const PLAY: &str = "305.1/play";
    const GRAVEYARD: &str = "Graveyard";

    #[test]
    fn test_usage() {
        let candidate = testing::play_candidate();
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let root = translate_holds(
            &rules::has_priority(events::Play::PLAYER),
            &CARD,
            &HOLDER,
            legality::DatalogLegality::CARD_VAR,
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(root, legality::DatalogLegality::holds_head(0));
        assert_eq!(next_hold, 1);
        assert_eq!(
            holds,
            vec![frogmyr::Rule {
                head: legality::DatalogLegality::holds_head(0),
                body: vec![
                    Literal::Pos(candidate),
                    Literal::Pos(Atom {
                        rel: legality::DatalogLegality::PRIORITY,
                        terms: vec![Term::Var(legality::DatalogLegality::PLAYER_VAR)],
                    }),
                ],
            }]
        );
        let blocker = rules::ArgRef::Arg(events::DeclareBlocker::BLOCKER);
        let attacker = rules::ArgRef::Arg(events::DeclareBlocker::ATTACKER);
        let sky_court = (!rules::has_keyword(keywords::flying().id))
            .of(events::DeclareBlocker::BLOCKER)
            | rules::has_keyword(keywords::flying().id).of(events::DeclareBlocker::ATTACKER);
        let candidate = testing::play_candidate();
        let mut sky_holds = Vec::new();
        let mut sky_next = 0;
        let sky_root = translate_holds(
            &sky_court,
            &blocker,
            &attacker,
            legality::DatalogLegality::CARD_VAR,
            &candidate,
            &mut sky_holds,
            &mut sky_next,
        )
        .unwrap();
        assert_eq!(sky_root, legality::DatalogLegality::holds_head(0));
        assert!(
            sky_holds.iter().any(|rule| rule.body.contains(&Literal::Pos(Atom {
                rel: legality::DatalogLegality::HAS_KEYWORD,
                terms: vec![
                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
                    Term::Val(Value::Sym(*keywords::flying().id)),
                ],
            }))),
            "the attacker's keyword is read on the second argument"
        );
        let mut sky_rules = vec![frogmyr::Rule {
            head: candidate.clone(),
            body: vec![Literal::Pos(candidate.clone())],
        }];
        sky_rules.extend(sky_holds);
        let program = frogmyr::Program { rules: sky_rules };
        let mut facts = frogmyr::Facts::default();
        let _ = facts.add(
            legality::DatalogLegality::PLAY_CANDIDATE,
            vec![Value::Sym("ground"), Value::Sym("sky")],
        );
        let _ = facts.add(
            legality::DatalogLegality::PLAY_CANDIDATE,
            vec![Value::Sym("sky"), Value::Sym("ground")],
        );
        let _ = facts.add(
            legality::DatalogLegality::HAS_KEYWORD,
            vec![Value::Sym("sky"), Value::Sym(*keywords::flying().id)],
        );
        let derived = program.evaluate(&facts).unwrap();
        assert!(derived.contains(&sky_root.rel, &[Value::Sym("ground"), Value::Sym("sky")]));
        assert!(!derived.contains(&sky_root.rel, &[Value::Sym("sky"), Value::Sym("ground")]));
    }

    #[test]
    fn a_source_of_quality_joins_through_the_stack_objects_source() {
        let card = rules::ArgRef::Arg(events::BecomeTarget::TARGET);
        let holder = rules::ArgRef::Arg(events::BecomeTarget::TARGETED_BY);
        let candidate = legality::DatalogLegality::candidate_for::<events::BecomeTarget>().head;
        let quality = rules::color(cards::Color::Black)
            .of(rules::ArgRef::SourceOf(events::BecomeTarget::TARGETED_BY));
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let root = translate_holds(
            &quality,
            &card,
            &holder,
            legality::DatalogLegality::CARD_VAR,
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(next_hold, 2);
        assert_eq!(holds.len(), 2);
        assert!(
            holds[1].body.contains(&Literal::Pos(Atom {
                rel: legality::DatalogLegality::SOURCE_OF,
                terms: vec![
                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
                    Term::Var(legality::DatalogLegality::SOURCE_VAR),
                ],
            })),
            "the quality is asked of the stack object's source"
        );
        assert!(
            holds[1].body.iter().any(|literal| matches!(
                literal,
                Literal::Pos(Atom { terms, .. })
                    if terms.contains(&Term::Var(legality::DatalogLegality::SOURCE_VAR))
            )),
            "the quality head must carry the source so the join binds the same object"
        );
        assert_eq!(root, legality::DatalogLegality::holds_head(1));
    }

    #[test]
    fn all_conjoins_the_children() {
        let candidate = testing::play_candidate();
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let condition =
            rules::has_priority(events::Play::PLAYER) & rules::active_player(events::Play::PLAYER);
        let root = translate_holds(
            &condition,
            &CARD,
            &HOLDER,
            legality::DatalogLegality::CARD_VAR,
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(root, legality::DatalogLegality::holds_head(0));
        assert_eq!(next_hold, 3);
        assert_eq!(holds.len(), 3);
        assert_eq!(
            holds[2],
            frogmyr::Rule {
                head: legality::DatalogLegality::holds_head(0),
                body: vec![
                    Literal::Pos(candidate),
                    Literal::Pos(legality::DatalogLegality::holds_head(1)),
                    Literal::Pos(legality::DatalogLegality::holds_head(2)),
                ],
            }
        );
    }

    #[test]
    fn any_disjoins_the_children() {
        let candidate = testing::play_candidate();
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let condition =
            rules::has_priority(events::Play::PLAYER) | rules::active_player(events::Play::PLAYER);
        let root = translate_holds(
            &condition,
            &CARD,
            &HOLDER,
            legality::DatalogLegality::CARD_VAR,
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(root, legality::DatalogLegality::holds_head(0));
        assert_eq!(next_hold, 3);
        assert_eq!(holds.len(), 4);
        assert_eq!(
            holds[1],
            frogmyr::Rule {
                head: legality::DatalogLegality::holds_head(0),
                body: vec![
                    Literal::Pos(candidate.clone()),
                    Literal::Pos(legality::DatalogLegality::holds_head(1)),
                ],
            }
        );
        assert_eq!(
            holds[3],
            frogmyr::Rule {
                head: legality::DatalogLegality::holds_head(0),
                body: vec![
                    Literal::Pos(candidate),
                    Literal::Pos(legality::DatalogLegality::holds_head(2)),
                ],
            }
        );
    }

    #[test]
    fn not_negates_the_child() {
        let candidate = testing::play_candidate();
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let condition = !rules::has_priority(events::Play::PLAYER);
        let root = translate_holds(
            &condition,
            &CARD,
            &HOLDER,
            legality::DatalogLegality::CARD_VAR,
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(root, legality::DatalogLegality::holds_head(0));
        assert_eq!(next_hold, 2);
        assert_eq!(holds.len(), 2);
        assert_eq!(
            holds[1],
            frogmyr::Rule {
                head: legality::DatalogLegality::holds_head(0),
                body: vec![
                    Literal::Pos(candidate),
                    Literal::Neg(legality::DatalogLegality::holds_head(1)),
                ],
            }
        );
    }

    #[test]
    fn of_a_compound_holds_when_the_inner_condition_holds() {
        let candidate = testing::play_candidate();
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let condition = (!rules::card_type(cards::CardType::Land)).of(events::Play::CARD);
        let root = translate_holds(
            &condition,
            &CARD,
            &HOLDER,
            legality::DatalogLegality::CARD_VAR,
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(root, legality::DatalogLegality::holds_head(0));
        assert_eq!(next_hold, 2);
        assert_eq!(holds.len(), 2);
        assert_eq!(
            holds[0],
            frogmyr::Rule {
                head: legality::DatalogLegality::holds_head(1),
                body: vec![
                    Literal::Pos(candidate.clone()),
                    Literal::Pos(Atom {
                        rel: legality::DatalogLegality::CARD_TYPE,
                        terms: vec![
                            Term::Var(legality::DatalogLegality::CARD_VAR),
                            Term::Val(Value::Sym(legality::DatalogLegality::LAND)),
                        ],
                    }),
                ],
            }
        );
        assert_eq!(
            holds[1],
            frogmyr::Rule {
                head: legality::DatalogLegality::holds_head(0),
                body: vec![
                    Literal::Pos(candidate),
                    Literal::Neg(legality::DatalogLegality::holds_head(1)),
                ],
            }
        );
        let candidate = legality::DatalogLegality::candidate_for::<events::Play>().head;
        for (condition, expected) in [
            (
                rules::has::<cards::Attacking>().of(events::Play::CARD),
                rules![holds_0(C, P) <- candidate(PLAY, C, P), has(C, attacking)],
            ),
            (
                rules::main_phase(),
                rules![holds_0(C, P) <- candidate(PLAY, C, P), step(S), main_step(S)],
            ),
            (
                rules::active_player(events::Play::PLAYER),
                rules![holds_0(C, P) <- candidate(PLAY, C, P), active(P)],
            ),
            (
                rules::in_zone(ZONE_GRAVEYARD.of(events::Play::PLAYER)).of(events::Play::CARD),
                rules![holds_0(C, P) <- candidate(PLAY, C, P), in_zone(C, GRAVEYARD, P)],
            ),
            (
                rules::points_to::<cards::Owner>(events::Play::PLAYER).of(events::Play::CARD),
                rules![holds_0(C, P) <- candidate(PLAY, C, P), owner(C, P)],
            ),
            (
                rules::Condition::True.of(events::Play::CARD.controller()),
                rules![holds_0(C, P) <- candidate(PLAY, C, P), controller(C, H)],
            ),
        ] {
            let mut golden = Vec::new();
            let mut golden_next = 0;
            let golden_root = translate_holds(
                &condition,
                &CARD,
                &HOLDER,
                legality::DatalogLegality::CARD_VAR,
                &candidate,
                &mut golden,
                &mut golden_next,
            )
            .unwrap();
            assert_eq!(golden_root, legality::DatalogLegality::holds_head(0));
            assert_eq!(golden, expected);
        }
    }

    #[test]
    fn exactly_one_holds_only_for_one_matching_creature() {
        let condition = rules::Condition::CountOf(
            Box::new(rules::card_type(cards::CardType::Creature)),
            rules::Comparison::Exactly(1),
        );
        for (creatures, expected) in [
            (&[][..], false),
            (&["a"][..], true),
            (&["a", "b"][..], false),
        ] {
            let candidate = testing::play_candidate();
            let mut holds = Vec::new();
            let mut next_hold = 0;
            let root = translate_holds(
                &condition,
                &CARD,
                &HOLDER,
                legality::DatalogLegality::CARD_VAR,
                &candidate,
                &mut holds,
                &mut next_hold,
            )
            .unwrap();
            let program = frogmyr::Program { rules: holds };
            let mut facts = frogmyr::Facts::default();
            let _ = facts.add(
                legality::DatalogLegality::PLAY_CANDIDATE,
                vec![Value::Sym("c"), Value::Sym("p")],
            );
            for creature in creatures {
                let _ = facts.add(
                    legality::DatalogLegality::CARD_TYPE,
                    vec![
                        Value::Sym(creature),
                        Value::Sym(legality::DatalogLegality::card_type_name(
                            cards::CardType::Creature,
                        )),
                    ],
                );
            }
            let derived = program.evaluate(&facts).unwrap();
            assert_eq!(
                derived.contains(&root.rel, &[Value::Sym("c"), Value::Sym("p")]),
                expected,
                "{creatures:?}"
            );
        }
    }

    #[test]
    fn or_less_one_holds_at_zero_and_one_matching_creatures() {
        let condition = rules::Condition::CountOf(
            Box::new(rules::card_type(cards::CardType::Creature)),
            rules::Comparison::OrLess(1),
        );
        for (creatures, expected) in [
            (&[][..], true),
            (&["a"][..], true),
            (&["a", "b"][..], false),
        ] {
            let candidate = testing::play_candidate();
            let mut holds = Vec::new();
            let mut next_hold = 0;
            let root = translate_holds(
                &condition,
                &CARD,
                &HOLDER,
                legality::DatalogLegality::CARD_VAR,
                &candidate,
                &mut holds,
                &mut next_hold,
            )
            .unwrap();
            let program = frogmyr::Program { rules: holds };
            let mut facts = frogmyr::Facts::default();
            let _ = facts.add(
                legality::DatalogLegality::PLAY_CANDIDATE,
                vec![Value::Sym("c"), Value::Sym("p")],
            );
            for creature in creatures {
                let _ = facts.add(
                    legality::DatalogLegality::CARD_TYPE,
                    vec![
                        Value::Sym(creature),
                        Value::Sym(legality::DatalogLegality::card_type_name(
                            cards::CardType::Creature,
                        )),
                    ],
                );
            }
            let derived = program.evaluate(&facts).unwrap();
            assert_eq!(
                derived.contains(&root.rel, &[Value::Sym("c"), Value::Sym("p")]),
                expected,
                "{creatures:?}"
            );
        }
    }

    #[test]
    fn every_other_count_comparison_holds_where_the_comparison_holds() {
        let comparisons = [
            rules::Comparison::OrMore(2),
            rules::Comparison::GreaterThan(0),
            rules::Comparison::GreaterThan(1),
            rules::Comparison::LessThan(2),
            rules::Comparison::Exactly(0),
            rules::Comparison::OrLess(0),
            rules::Comparison::LessThan(1),
            rules::Comparison::OrMore(0),
            rules::Comparison::LessThan(0),
        ];
        for comparison in comparisons {
            let condition = rules::Condition::CountOf(
                Box::new(rules::card_type(cards::CardType::Creature)),
                comparison.clone(),
            );
            for count in 0_i32..=3 {
                let candidate = testing::play_candidate();
                let mut holds = Vec::new();
                let mut next_hold = 0;
                let root = translate_holds(
                    &condition,
                    &CARD,
                    &HOLDER,
                    legality::DatalogLegality::CARD_VAR,
                    &candidate,
                    &mut holds,
                    &mut next_hold,
                )
                .unwrap();
                let program = frogmyr::Program { rules: holds };
                let mut facts = frogmyr::Facts::default();
                let _ = facts.add(
                    legality::DatalogLegality::PLAY_CANDIDATE,
                    vec![Value::Sym("c"), Value::Sym("p")],
                );
                for index in 0..count {
                    let name: &'static str = match index {
                        0 => "a",
                        1 => "b",
                        _ => "d",
                    };
                    let _ = facts.add(
                        legality::DatalogLegality::CARD_TYPE,
                        vec![
                            Value::Sym(name),
                            Value::Sym(legality::DatalogLegality::card_type_name(
                                cards::CardType::Creature,
                            )),
                        ],
                    );
                }
                let derived = program.evaluate(&facts).unwrap();
                assert_eq!(
                    derived.contains(&root.rel, &[Value::Sym("c"), Value::Sym("p")]),
                    comparison.holds(count),
                    "{comparison:?} at {count}"
                );
            }
        }
    }
}
