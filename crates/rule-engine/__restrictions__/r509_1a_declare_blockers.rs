use crate::rules::prelude::*;

/// 509.1a The defending player chooses which creatures they control, if any, will block. The
/// chosen creatures must be untapped and they can’t also be battles. For each of the chosen
/// creatures, the defending player chooses one creature for it to block that’s attacking that
/// player, a planeswalker they control, or a battle they protect.
///
/// # See also
///
/// 509.1b The defending player checks each creature they control to see whether it’s affected
/// by any restrictions (effects that say a creature can’t block, or that it can’t block unless
/// some condition is met). If any restrictions are being disobeyed, the declaration of
/// blockers is illegal.
///
/// 702.9b A creature with flying can’t be blocked except by creatures with flying and/or
/// reach. A creature with flying can block a creature with or without flying. (See rule 509,
/// “Declare Blockers Step,” and rule 702.17, “Reach.”)
///
/// 702.17b A creature with flying can’t be blocked except by creatures with flying and/or
/// reach. (See rule 509, “Declare Blockers Step,” and rule 702.9, “Flying.”)
pub fn r509_1a_declare_blockers() -> Vec<rules::Restriction> {
    vec![
        forbid(!DeclareBlocker::BLOCKER.is::<cards::Creature>())
            .citing(declare_blocker::NOT_A_CREATURE),
        forbid(
            !DeclareBlocker::BLOCKER.is::<cards::OnBattlefield>()
                | !DeclareBlocker::BLOCKER.controlled_by(DeclareBlocker::PLAYER),
        )
        .citing(declare_blocker::NOT_CONTROLLED),
        forbid(DeclareBlocker::BLOCKER.is::<cards::Tapped>()).citing(declare_blocker::TAPPED),
    ]
}

#[cfg(test)]
mod tests {
    use crate::datalog::assert_datalog::assert_datalog;
    use crate::datalog::relations::*;
    use frogmyr::Value;
    use vocabulary::logic::event::Event;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::cross_checks;
    use crate::datalog;
    use crate::events;
    use crate::keywords;
    use crate::players;
    use crate::testing::FOREST;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TEST_TAPPED_SENTRY;
    use crate::testing::TYPHOID_RATS;
    use crate::testing::TestResult;
    use crate::testing::WIND_DRAKE;

    use super::*;

    #[test]
    fn test_usage() {
        let restrictions = r509_1a_declare_blockers();
        assert_eq!(restrictions.len(), 3);
        assert_eq!(restrictions[0].id, declare_blocker::NOT_A_CREATURE);
        assert_eq!(
            restrictions[0].condition,
            !(!DeclareBlocker::BLOCKER.is::<cards::Creature>())
        );
        assert_eq!(restrictions[1].id, declare_blocker::NOT_CONTROLLED);
        assert_eq!(
            restrictions[1].condition,
            !(!DeclareBlocker::BLOCKER.is::<cards::OnBattlefield>()
                | !DeclareBlocker::BLOCKER.controlled_by(DeclareBlocker::PLAYER))
        );
        assert_eq!(restrictions[2].id, declare_blocker::TAPPED);
    }

    #[test]
    fn translation_matches_the_rule() {
        let mut datalog_rules = rules![
            violates(DeclareBlocker::ID, X, Y, declare_blocker::NOT_A_CREATURE)
                <- candidate(DeclareBlocker::ID, X, Y), !has(X, creature),
                   !waived(DeclareBlocker::ID, X, Y, declare_blocker::NOT_A_CREATURE);
            violates(DeclareBlocker::ID, X, Y, declare_blocker::TAPPED)
                <- candidate(DeclareBlocker::ID, X, Y), has(X, tapped),
                   !waived(DeclareBlocker::ID, X, Y, declare_blocker::TAPPED)
        ];
        let atom = |rel: &'static str, terms: Vec<frogmyr::Term>| frogmyr::Atom {
            rel: frogmyr::Rel(rel),
            terms,
        };
        let event = frogmyr::Term::Val(frogmyr::Value::from(events::DeclareBlocker::ID));
        let id = frogmyr::Term::Val(frogmyr::Value::from(declare_blocker::NOT_CONTROLLED));
        let body = |condition: frogmyr::Literal| {
            vec![
                frogmyr::Literal::Pos(atom(
                    "candidate",
                    vec![
                        event,
                        frogmyr::Term::Var(datalog::Solver::X_VAR),
                        frogmyr::Term::Var(datalog::Solver::Y_VAR),
                    ],
                )),
                condition,
                frogmyr::Literal::Neg(atom(
                    "waived",
                    vec![
                        event,
                        frogmyr::Term::Var(datalog::Solver::X_VAR),
                        frogmyr::Term::Var(datalog::Solver::Y_VAR),
                        id,
                    ],
                )),
            ]
        };
        for condition in [
            frogmyr::Literal::Neg(atom(
                "has",
                vec![
                    frogmyr::Term::Var(datalog::Solver::X_VAR),
                    frogmyr::Term::Val(frogmyr::Value::Sym("on_battlefield")),
                ],
            )),
            frogmyr::Literal::Neg(atom(
                "you_control",
                vec![frogmyr::Term::Var(datalog::Solver::X_VAR)],
            )),
        ] {
            datalog_rules.push(frogmyr::Rule {
                head: atom(
                    "violates",
                    vec![
                        event,
                        frogmyr::Term::Var(datalog::Solver::X_VAR),
                        frogmyr::Term::Var(datalog::Solver::Y_VAR),
                        id,
                    ],
                ),
                body: body(condition),
            });
        }
        assert_datalog!(r509_1a_declare_blockers(), datalog_rules);
    }

    #[test]
    fn production_translation_agrees_with_the_new_path_for_a_tapped_blocker() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS]),
            P2.battlefield_tapped([GRIZZLY_BEARS]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p2);
            let event = events::DeclareBlocker {
                blocker: *bears,
                attacker: *rats,
                player: viewer,
            };
            let verdicts =
                cross_checks::assert_translation_matches::assert_new_translation_matches_old(
                    answers, &event, viewer, 4,
                );
            assert!(
                verdicts.contains(&(
                    datalog::Solver::VIOLATES,
                    vec![
                        Value::Sym(*events::DeclareBlocker::ID),
                        Value::Entity(bears.to_bits()),
                        Value::Entity(rats.to_bits()),
                        Value::Sym(declare_blocker::TAPPED.card),
                    ]
                )),
                "a tapped creature cannot block"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn production_translation_agrees_with_the_new_path_for_a_non_creature() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([TYPHOID_RATS]), P2.battlefield([FOREST])]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [land] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p2);
            let event = events::DeclareBlocker {
                blocker: *land,
                attacker: *rats,
                player: viewer,
            };
            let verdicts =
                cross_checks::assert_translation_matches::assert_new_translation_matches_old(
                    answers, &event, viewer, 4,
                );
            assert!(
                verdicts.contains(&(
                    datalog::Solver::VIOLATES,
                    vec![
                        Value::Sym(*events::DeclareBlocker::ID),
                        Value::Entity(land.to_bits()),
                        Value::Entity(rats.to_bits()),
                        Value::Sym(declare_blocker::NOT_A_CREATURE.card),
                    ]
                )),
                "a non-creature permanent cannot block"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn production_translation_agrees_with_the_new_path_for_a_hand_card() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([TYPHOID_RATS]), P2.hand([GRIZZLY_BEARS])]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [bears] = game.player(p2).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p2);
            let event = events::DeclareBlocker {
                blocker: *bears,
                attacker: *rats,
                player: viewer,
            };
            let verdicts =
                cross_checks::assert_translation_matches::assert_new_translation_matches_old(
                    answers, &event, viewer, 4,
                );
            assert!(
                verdicts.contains(&(
                    datalog::Solver::VIOLATES,
                    vec![
                        Value::Sym(*events::DeclareBlocker::ID),
                        Value::Entity(bears.to_bits()),
                        Value::Entity(rats.to_bits()),
                        Value::Sym(declare_blocker::NOT_CONTROLLED.card),
                    ]
                )),
                "a card that is not on the battlefield cannot block"
            );
            assert!(
                !verdicts.contains(&(
                    datalog::Solver::VIOLATES,
                    vec![
                        Value::Sym(*events::DeclareBlocker::ID),
                        Value::Entity(bears.to_bits()),
                        Value::Entity(rats.to_bits()),
                        Value::Sym(declare_blocker::TAPPED.card),
                    ]
                )),
                "an untapped card in hand passes the TAPPED restriction"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn production_translation_agrees_with_the_new_path_for_a_waiver() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS]),
            P2.battlefield_tapped([TEST_TAPPED_SENTRY]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [sentry] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TEST_TAPPED_SENTRY)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p2);
            let event = events::DeclareBlocker {
                blocker: *sentry,
                attacker: *rats,
                player: viewer,
            };
            let verdicts =
                cross_checks::assert_translation_matches::assert_new_translation_matches_old(
                    answers, &event, viewer, 4,
                );
            assert!(
                !verdicts.contains(&(
                    datalog::Solver::VIOLATES,
                    vec![
                        Value::Sym(*events::DeclareBlocker::ID),
                        Value::Entity(sentry.to_bits()),
                        Value::Entity(rats.to_bits()),
                        Value::Sym(declare_blocker::TAPPED.card),
                    ]
                )),
                "a creature that waives TAPPED can block while tapped"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn production_translation_agrees_with_the_new_path_with_card_restrictions() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WIND_DRAKE]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p2);
            let event = events::DeclareBlocker {
                blocker: *bears,
                attacker: *drake,
                player: viewer,
            };
            let verdicts =
                cross_checks::assert_translation_matches::assert_new_translation_matches_old(
                    answers, &event, viewer, 4,
                );
            assert!(
                verdicts.contains(&(
                    datalog::Solver::VIOLATES,
                    vec![
                        Value::Sym(*events::DeclareBlocker::ID),
                        Value::Entity(bears.to_bits()),
                        Value::Entity(drake.to_bits()),
                        Value::Sym(keywords::flying::BLOCKERS.card),
                    ]
                )),
                "a creature without flying or reach cannot block a flyer"
            );
            for id in [
                declare_blocker::NOT_A_CREATURE.card,
                declare_blocker::NOT_CONTROLLED.card,
                declare_blocker::TAPPED.card,
            ] {
                assert!(
                    !verdicts.contains(&(
                        datalog::Solver::VIOLATES,
                        vec![
                            Value::Sym(*events::DeclareBlocker::ID),
                            Value::Entity(bears.to_bits()),
                            Value::Entity(drake.to_bits()),
                            Value::Sym(id),
                        ]
                    )),
                    "an untapped creature on the battlefield passes the base restriction {id}"
                );
            }
        })
        .unwrap();
        Ok(())
    }
}
