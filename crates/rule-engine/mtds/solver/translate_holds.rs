use crate::rules;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;

use crate::datalog;

pub fn translate_holds(
    condition: &rules::Condition,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    subject: &'static str,
    candidate: &Atom,
    holds: &mut Vec<Rule>,
    next_hold: &mut usize,
) -> Result<Atom, datalog::TranslationError> {
    use crate::datalog::Solver as L;

    fn recursion(
        condition: &rules::Condition,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        subject: &'static str,
        candidate: &Atom,
        holds: &mut Vec<Rule>,
        next_hold: &mut usize,
    ) -> Result<Atom, datalog::TranslationError> {
        let holds_head_for = |next: &mut usize| {
            let atom = L::holds_head(*next);
            *next = next.saturating_add(1);
            if subject != L::SOURCE_VAR {
                return atom;
            }
            let terms = [datalog::X_VAR, datalog::Y_VAR, L::SOURCE_VAR];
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
                    datalog::X_VAR
                } else {
                    datalog::Y_VAR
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
                L::happened_holds(condition, subject, candidate, holds, next_hold)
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
    use crate::RESOLUTION_CAUSE;
    use crate::cards;
    use crate::datalog;
    use crate::datalog::relations::__frogmyr_relation_active;
    use crate::datalog::relations::__frogmyr_relation_candidate;
    use crate::datalog::relations::__frogmyr_relation_controller;
    use crate::datalog::relations::__frogmyr_relation_has;
    use crate::datalog::relations::__frogmyr_relation_holds_0;
    use crate::datalog::relations::__frogmyr_relation_in_zone;
    use crate::datalog::relations::__frogmyr_relation_main_step;
    use crate::datalog::relations::__frogmyr_relation_owner;
    use crate::datalog::relations::__frogmyr_relation_step;
    use crate::events;
    use crate::keywords;
    use crate::rules;
    use crate::testing::EventKind;
    use crate::testing::Sample;
    use crate::testing::SnapshotA;
    use crate::testing::SnapshotB;
    use crate::testing::SnapshotCombat;
    use crate::testing::TestResult;
    use crate::testing::sample;
    use crate::testing::snapshot_a;
    use crate::testing::snapshot_b;
    use crate::testing::snapshot_combat;
    use crate::testing::translate_holds_unbound;
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;
    use frogmyr::rules;
    use magic_vocabulary::logic::event::Event;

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
            datalog::X_VAR,
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(root, datalog::Solver::holds_head(0));
        assert_eq!(next_hold, 1);
        assert_eq!(
            holds,
            vec![frogmyr::Rule {
                head: datalog::Solver::holds_head(0),
                body: vec![
                    Literal::Pos(candidate),
                    Literal::Pos(Atom {
                        rel: datalog::PRIORITY,
                        terms: vec![Term::Var(datalog::Y_VAR)],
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
            datalog::X_VAR,
            &candidate,
            &mut sky_holds,
            &mut sky_next,
        )
        .unwrap();
        assert_eq!(sky_root, datalog::Solver::holds_head(0));
        assert!(
            sky_holds.iter().any(|rule| rule.body.contains(&Literal::Pos(Atom {
                rel: datalog::Solver::CONSIDERED_HAS_KEYWORD,
                terms: vec![
                    Term::Var(datalog::Y_VAR),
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
        sky_rules.extend(datalog::Ruleset::considered_rules());
        let program = frogmyr::Program { rules: sky_rules };
        let mut facts = frogmyr::Facts::default();
        let _ = facts.add(
            datalog::Solver::PLAY_CANDIDATE,
            vec![Value::Sym("ground"), Value::Sym("sky")],
        );
        let _ = facts.add(
            datalog::Solver::PLAY_CANDIDATE,
            vec![Value::Sym("sky"), Value::Sym("ground")],
        );
        let _ = facts.add(
            datalog::HAS_KEYWORD,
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
        let candidate = datalog::Solver::candidate_for::<events::BecomeTarget>()[0].head.clone();
        let quality = magic_vocabulary::card_text::color(cards::Color::Black)
            .of(rules::ArgRef::SourceOf(events::BecomeTarget::TARGETED_BY));
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let root = translate_holds(
            &quality,
            &card,
            &holder,
            datalog::X_VAR,
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(next_hold, 2);
        assert_eq!(holds.len(), 2);
        assert!(
            holds[1].body.contains(&Literal::Pos(Atom {
                rel: datalog::Solver::SOURCE_OF,
                terms: vec![
                    Term::Var(datalog::Y_VAR),
                    Term::Var(datalog::Solver::SOURCE_VAR),
                ],
            })),
            "the quality is asked of the stack object's source"
        );
        assert!(
            holds[1].body.iter().any(|literal| matches!(
                literal,
                Literal::Pos(Atom { terms, .. })
                    if terms.contains(&Term::Var(datalog::Solver::SOURCE_VAR))
            )),
            "the quality head must carry the source so the join binds the same object"
        );
        assert_eq!(root, datalog::Solver::holds_head(1));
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
            datalog::X_VAR,
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(root, datalog::Solver::holds_head(0));
        assert_eq!(next_hold, 3);
        assert_eq!(holds.len(), 3);
        assert_eq!(
            holds[2],
            frogmyr::Rule {
                head: datalog::Solver::holds_head(0),
                body: vec![
                    Literal::Pos(candidate),
                    Literal::Pos(datalog::Solver::holds_head(1)),
                    Literal::Pos(datalog::Solver::holds_head(2)),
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
            datalog::X_VAR,
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(root, datalog::Solver::holds_head(0));
        assert_eq!(next_hold, 3);
        assert_eq!(holds.len(), 4);
        assert_eq!(
            holds[1],
            frogmyr::Rule {
                head: datalog::Solver::holds_head(0),
                body: vec![
                    Literal::Pos(candidate.clone()),
                    Literal::Pos(datalog::Solver::holds_head(1)),
                ],
            }
        );
        assert_eq!(
            holds[3],
            frogmyr::Rule {
                head: datalog::Solver::holds_head(0),
                body: vec![
                    Literal::Pos(candidate),
                    Literal::Pos(datalog::Solver::holds_head(2)),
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
            datalog::X_VAR,
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(root, datalog::Solver::holds_head(0));
        assert_eq!(next_hold, 2);
        assert_eq!(holds.len(), 2);
        assert_eq!(
            holds[1],
            frogmyr::Rule {
                head: datalog::Solver::holds_head(0),
                body: vec![
                    Literal::Pos(candidate),
                    Literal::Neg(datalog::Solver::holds_head(1)),
                ],
            }
        );
    }

    #[test]
    fn of_a_compound_holds_when_the_inner_condition_holds() {
        let candidate = testing::play_candidate();
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let condition = (!rules::Condition::from(magic_vocabulary::card_text::card_type(
            cards::CardType::Land,
        )))
        .of(events::Play::CARD);
        let root = translate_holds(
            &condition,
            &CARD,
            &HOLDER,
            datalog::X_VAR,
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(root, datalog::Solver::holds_head(0));
        assert_eq!(next_hold, 2);
        assert_eq!(holds.len(), 2);
        assert_eq!(
            holds[0],
            frogmyr::Rule {
                head: datalog::Solver::holds_head(1),
                body: vec![
                    Literal::Pos(candidate.clone()),
                    Literal::Pos(Atom {
                        rel: datalog::Solver::CONSIDERED_CARD_TYPE,
                        terms: vec![
                            Term::Var(datalog::X_VAR),
                            Term::Val(Value::Sym(datalog::LAND)),
                        ],
                    }),
                ],
            }
        );
        assert_eq!(
            holds[1],
            frogmyr::Rule {
                head: datalog::Solver::holds_head(0),
                body: vec![
                    Literal::Pos(candidate),
                    Literal::Neg(datalog::Solver::holds_head(1)),
                ],
            }
        );
        let candidate = datalog::Solver::candidate_for::<events::Play>()[0].head.clone();
        for (condition, expected) in [
            (
                rules::has::<cards::Attacking>().of(events::Play::CARD),
                rules![holds_0(X, Y) <- candidate(PLAY, X, Y), has(X, attacking)],
            ),
            (
                rules::main_phase(),
                rules![holds_0(X, Y) <- candidate(PLAY, X, Y), step(S), main_step(S)],
            ),
            (
                rules::active_player(events::Play::PLAYER),
                rules![holds_0(X, Y) <- candidate(PLAY, X, Y), active(Y)],
            ),
            (
                rules::in_zone(ZONE_GRAVEYARD.of(events::Play::PLAYER)).of(events::Play::CARD),
                rules![holds_0(X, Y) <- candidate(PLAY, X, Y), in_zone(X, GRAVEYARD, Y)],
            ),
            (
                rules::points_to::<cards::Owner>(events::Play::PLAYER).of(events::Play::CARD),
                rules![holds_0(X, Y) <- candidate(PLAY, X, Y), owner(X, Y)],
            ),
            (
                rules::Condition::True.of(events::Play::CARD.controller()),
                rules![holds_0(X, Y) <- candidate(PLAY, X, Y), controller(X, H)],
            ),
        ] {
            let mut golden = Vec::new();
            let mut golden_next = 0;
            let golden_root = translate_holds(
                &condition,
                &CARD,
                &HOLDER,
                datalog::X_VAR,
                &candidate,
                &mut golden,
                &mut golden_next,
            )
            .unwrap();
            assert_eq!(golden_root, datalog::Solver::holds_head(0));
            assert_eq!(golden, expected);
        }
    }

    #[test]
    fn exactly_one_holds_only_for_one_matching_creature() {
        let condition = rules::Condition::CountOf(
            Box::new(rules::Condition::from(
                magic_vocabulary::card_text::card_type(cards::CardType::Creature),
            )),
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
                datalog::X_VAR,
                &candidate,
                &mut holds,
                &mut next_hold,
            )
            .unwrap();
            holds.extend(datalog::Ruleset::considered_rules());
            let program = frogmyr::Program { rules: holds };
            let mut facts = frogmyr::Facts::default();
            let _ = facts.add(
                datalog::Solver::PLAY_CANDIDATE,
                vec![Value::Sym("c"), Value::Sym("p")],
            );
            for creature in creatures {
                let _ = facts.add(
                    datalog::CARD_TYPE,
                    vec![
                        Value::Sym(creature),
                        Value::Sym(datalog::Solver::card_type_name(cards::CardType::Creature)),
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
            Box::new(rules::Condition::from(
                magic_vocabulary::card_text::card_type(cards::CardType::Creature),
            )),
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
                datalog::X_VAR,
                &candidate,
                &mut holds,
                &mut next_hold,
            )
            .unwrap();
            holds.extend(datalog::Ruleset::considered_rules());
            let program = frogmyr::Program { rules: holds };
            let mut facts = frogmyr::Facts::default();
            let _ = facts.add(
                datalog::Solver::PLAY_CANDIDATE,
                vec![Value::Sym("c"), Value::Sym("p")],
            );
            for creature in creatures {
                let _ = facts.add(
                    datalog::CARD_TYPE,
                    vec![
                        Value::Sym(creature),
                        Value::Sym(datalog::Solver::card_type_name(cards::CardType::Creature)),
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
                Box::new(rules::Condition::from(
                    magic_vocabulary::card_text::card_type(cards::CardType::Creature),
                )),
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
                    datalog::X_VAR,
                    &candidate,
                    &mut holds,
                    &mut next_hold,
                )
                .unwrap();
                holds.extend(datalog::Ruleset::considered_rules());
                let program = frogmyr::Program { rules: holds };
                let mut facts = frogmyr::Facts::default();
                let _ = facts.add(
                    datalog::Solver::PLAY_CANDIDATE,
                    vec![Value::Sym("c"), Value::Sym("p")],
                );
                for index in 0..count {
                    let name: &'static str = match index {
                        0 => "a",
                        1 => "b",
                        _ => "d",
                    };
                    let _ = facts.add(
                        datalog::CARD_TYPE,
                        vec![
                            Value::Sym(name),
                            Value::Sym(datalog::Solver::card_type_name(cards::CardType::Creature)),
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

    #[test]
    #[rustfmt::skip]
    fn known_gaps() -> TestResult {
        let templates: Vec<rules::Condition> = vec![
            rules::Condition::Spell,
            rules::Condition::ControlledBy(rules::Players::You),
            rules::Condition::OwnedBy(rules::Players::You),
            rules::Condition::Enchanted,
            rules::Condition::Each(rules::Players::You, Box::new(rules::life().is(rules::Value(20).or_more()))),
            rules::Condition::AnyPlayer(rules::Players::All, Box::new(rules::life().is(rules::Value(20).or_more()))),
            rules::Condition::ArgCounter(rules::ArgId("kind"), magic_vocabulary::TIME),
            rules::Condition::ArgAtLeastRemainingToughness(events::DealDamage::AMOUNT),
            rules::Condition::Count(events::DealDamage::AMOUNT, rules::Comparison::OrMore(1)),
            rules::Condition::CausedBy(RESOLUTION_CAUSE),
            rules::Condition::EventIs(events::Attack::ID, rules::ArgRef::Arg(events::Attack::ATTACKER)),
            rules::Condition::Defines(magic_vocabulary::ATTACK.named().unwrap()),
            rules::Condition::EachAssigned(Box::new(magic_vocabulary::card_text::permanent()), magic_vocabulary::LETHAL_DAMAGE.named().unwrap()),
            rules::Condition::PaidAlternativeCost(magic_vocabulary::terms::KeywordId("702.34a/flashback"), 0),
            rules::Condition::PaidAdditionalCost(magic_vocabulary::terms::KeywordId("702.33a/kicker"), 0),
        ];
        let sampled: Vec<Sample> = templates.iter().map(sample).collect();
        assert_eq!(sampled.len(), 15, "known_gaps: one template per gap variant");
        let mut names: Vec<&str> = sampled.iter().filter_map(|gap| gap.known_gap).collect();
        assert_eq!(names.len(), sampled.len(), "known_gaps: every template must sample to a known gap");
        names.sort_unstable();
        assert_eq!(names, ["AnyPlayer", "ArgAtLeastRemainingToughness", "ArgCounter", "CausedBy", "ControlledBy", "Count", "Defines", "Each", "EachAssigned", "Enchanted", "EventIs", "OwnedBy", "PaidAdditionalCost", "PaidAlternativeCost", "Spell"]);
        for gap in &sampled {
            let name = gap.known_gap.unwrap();
            let translated = match gap.event {
                EventKind::Play => translate_holds_unbound::<events::Play>(&gap.condition),
                EventKind::AbilityContext => translate_holds_unbound::<events::AbilityContext>(&gap.condition),
                EventKind::DealDamage => translate_holds_unbound::<events::DealDamage>(&gap.condition),
                EventKind::Attack => translate_holds_unbound::<events::Attack>(&gap.condition),
                EventKind::AssignCombatDamage => translate_holds_unbound::<events::AssignCombatDamage>(&gap.condition),
                other => panic!("{name}: a gap sample must name a special event kind, found {other:?}"),
            };
            assert!(matches!(translated, Err(datalog::TranslationError::Untranslatable(_))), "{name}: the Datalog route must stay untranslatable while sample() marks it a gap, found {translated:?}");
        }
        let condition_for = |name: &str| sampled.iter().find(|gap| gap.known_gap == Some(name)).unwrap().condition.clone();
        let SnapshotA { mut game, bears, wolf, p1, p2, .. } = snapshot_a()?;
        game.read_rules(|answers, _legal| {
            let play_bears = events::Play { card: bears, player: p1.id };
            let play_wolf = events::Play { card: wolf, player: p1.id };
            assert!(!answers.rules.eval(&condition_for("Spell"), &play_bears, Some(bears)), "Spell: a battlefield permanent is not a spell in snapshot A");
            assert!(answers.rules.eval(&condition_for("ControlledBy"), &play_bears, Some(bears)), "ControlledBy(You): P1 attempts to play and controls Grizzly Bears");
            assert!(!answers.rules.eval(&condition_for("ControlledBy"), &play_wolf, Some(wolf)), "ControlledBy(You): P1 attempts to play but Watchwolf is controlled by P2");
            assert!(answers.rules.eval(&condition_for("OwnedBy"), &play_bears, Some(bears)), "OwnedBy(You): P1 attempts to play and owns Grizzly Bears");
            assert!(!answers.rules.eval(&condition_for("OwnedBy"), &play_wolf, Some(wolf)), "OwnedBy(You): P1 attempts to play but Watchwolf is owned by P2");
            assert!(!answers.rules.eval(&condition_for("Enchanted"), &play_bears, Some(bears)), "Enchanted: no aura source resolves on a Play event in snapshot A");
            assert!(!answers.rules.eval(&condition_for("PaidAlternativeCost"), &play_bears, Some(bears)), "PaidAlternativeCost: Grizzly Bears were not cast with flashback in snapshot A");
            assert!(!answers.rules.eval(&condition_for("PaidAdditionalCost"), &play_bears, Some(bears)), "PaidAdditionalCost: Grizzly Bears were not cast with kicker in snapshot A");
            let bears_context = events::AbilityContext { spell_or_ability: bears };
            let wolf_context = events::AbilityContext { spell_or_ability: wolf };
            assert!(answers.rules.eval(&condition_for("Each"), &bears_context, Some(bears)), "Each(You): P1 has at least 20 life in snapshot A");
            assert!(!answers.rules.eval(&condition_for("Each"), &wolf_context, Some(wolf)), "Each(You): P2 has less than 20 life in snapshot A");
            assert!(answers.rules.eval(&condition_for("AnyPlayer"), &bears_context, Some(bears)), "AnyPlayer(All): some player has at least 20 life in snapshot A");
            let lethal = events::DealDamage { source: bears, recipient: wolf, amount: 3, cause: RESOLUTION_CAUSE };
            assert!(!answers.rules.eval(&condition_for("ArgCounter"), &lethal, Some(bears)), "ArgCounter: DealDamage carries no kind counter argument");
            assert!(answers.rules.eval(&condition_for("ArgAtLeastRemainingToughness"), &lethal, Some(bears)), "ArgAtLeastRemainingToughness: 3 damage is at least Grizzly Bears remaining toughness 2");
            assert!(!answers.rules.eval(&condition_for("ArgAtLeastRemainingToughness"), &events::DealDamage { amount: 1, ..lethal }, Some(bears)), "ArgAtLeastRemainingToughness: 1 damage is below Grizzly Bears remaining toughness 2");
            assert!(answers.rules.eval(&condition_for("Count"), &lethal, Some(bears)), "Count: a DealDamage amount of 3 is at least 1");
            assert!(!answers.rules.eval(&condition_for("Count"), &events::DealDamage { amount: 0, ..lethal }, Some(bears)), "Count: a DealDamage amount of 0 is not at least 1");
            assert!(answers.rules.eval(&condition_for("CausedBy"), &lethal, Some(bears)), "CausedBy(RESOLUTION_CAUSE): this DealDamage was caused by resolution");
            assert!(!answers.rules.eval(&condition_for("CausedBy"), &events::DealDamage { cause: events::AssignCombatDamage::ID, ..lethal }, Some(bears)), "CausedBy(RESOLUTION_CAUSE): this DealDamage was caused by combat damage assignment");
            let attack = events::Attack { attacker: bears, player: p2.id };
            assert!(answers.rules.eval(&condition_for("EventIs"), &attack, Some(bears)), "EventIs(Attack, ATTACKER): Grizzly Bears are the attacker");
            assert!(!answers.rules.eval(&condition_for("EventIs"), &attack, Some(wolf)), "EventIs(Attack, ATTACKER): Watchwolf is not the attacker");
            assert!(answers.rules.eval(&condition_for("Defines"), &attack, Some(bears)), "Defines(ATTACK): Grizzly Bears attacking defines ATTACK");
            assert!(!answers.rules.eval(&condition_for("Defines"), &attack, Some(*p1.id)), "Defines(ATTACK): P1 is not the attacking creature");
        }).unwrap();
        let SnapshotB { mut game, bolt, bears, p1, .. } = snapshot_b()?;
        game.read_rules(|answers, _legal| {
            assert!(answers.rules.eval(&condition_for("Spell"), &events::Play { card: bolt, player: p1.id }, Some(bolt)), "Spell: Lightning Bolt on the stack is a spell");
            assert!(!answers.rules.eval(&condition_for("Spell"), &events::Play { card: bears, player: p1.id }, Some(bears)), "Spell: Grizzly Bears on the battlefield is not a spell");
        }).unwrap();
        let SnapshotCombat { mut game, rats, blocker, .. } = snapshot_combat()?;
        game.read_rules(|answers, _legal| {
            let assignment = events::AssignCombatDamage { target: blocker, source: rats, amount: 1 };
            assert!(!answers.rules.eval(&condition_for("EachAssigned"), &assignment, Some(blocker)), "EachAssigned: eval without a damage proposal is false in the combat snapshot");
        }).unwrap();
        Ok(())
    }
}
