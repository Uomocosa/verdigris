use crate::rules::prelude::*;

/// 508.1a The active player chooses which creatures that they control, if any, will attack.
/// The chosen creatures must be untapped, they can’t also be battles, and each one must either
/// have haste or have been controlled by the active player continuously since the turn began.
///
/// # See also
///
/// 302.6. A creature’s activated ability with the tap symbol or the untap symbol in its
/// activation cost can’t be activated unless the creature has been under its controller’s
/// control continuously since their most recent turn began. A creature can’t attack unless it
/// has been under its controller’s control continuously since their most recent turn began.
/// This rule is informally called the “summoning sickness” rule.
///
/// 702.10b If a creature has haste, it can attack even if it hasn’t been controlled by its
/// controller continuously since their most recent turn began. (See rule 302.6.)
///
/// 508.1c The active player checks each creature they control to see whether it’s affected by
/// any restrictions (effects that say a creature can’t attack, or that it can’t attack unless
/// some condition is met). If any restrictions are being disobeyed, the declaration of
/// attackers is illegal.
///
/// # Notes
///
/// `Attack::PLAYER` is the player being attacked at every stage (508.1b, 508.3a), so this check
/// does not read a player argument of the event at all. 506.2 makes the active player the attacking
/// player, so 508.1a's control condition is `active_player(Attack::ATTACKER.controller())`: the
/// attacker is controlled by the active player. The same condition holds in the Rust evaluator and
/// both Datalog translations; the restrictions that read `attack()`'s player role (`.by(..)` /
/// `.except_by(..)`) see the attacked player.
///
/// 508.1b If the defending player controls any planeswalkers, is the protector of any battles, or
/// the game allows the active player to attack multiple other players, the active player announces
/// which player, planeswalker, or battle each of the chosen creatures is attacking.
pub fn r508_1a_declare_attackers() -> Vec<rules::Restriction> {
    vec![
        forbid(!Attack::ATTACKER.is::<cards::Creature>()).citing(attack::NOT_A_CREATURE),
        forbid(
            !Attack::ATTACKER.is::<cards::OnBattlefield>()
                | !rules::active_player(Attack::ATTACKER.controller()),
        )
        .citing(attack::NOT_CONTROLLED),
        forbid(Attack::ATTACKER.is::<cards::Tapped>()).citing(attack::TAPPED),
        forbid(Attack::ATTACKER.is::<cards::SummoningSick>()).citing(attack::SUMMONING_SICK),
    ]
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::cards;
    use crate::cross_checks;
    use crate::datalog;
    use crate::datalog::assert_datalog::assert_datalog;
    use crate::datalog::relations::*;
    use crate::events;
    use crate::mana;
    use crate::players;
    use crate::testing::FOREST;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TEST_BATTLE_FERVOR;
    use crate::testing::TestResult;
    use crate::testing::WALKING_CORPSE;
    use vocabulary::logic::event::Event;

    use super::*;

    #[test]
    fn test_usage() {
        let restrictions = r508_1a_declare_attackers();
        assert_eq!(restrictions.len(), 4);
        assert_eq!(restrictions[0].id, attack::NOT_A_CREATURE);
        assert_eq!(
            restrictions[0].condition,
            !(!Attack::ATTACKER.is::<cards::Creature>())
        );
        assert_eq!(restrictions[1].id, attack::NOT_CONTROLLED);
        assert_eq!(
            restrictions[1].condition,
            !(!Attack::ATTACKER.is::<cards::OnBattlefield>()
                | !rules::active_player(Attack::ATTACKER.controller()))
        );
        assert_eq!(restrictions[2].id, attack::TAPPED);
        assert_eq!(restrictions[3].id, attack::SUMMONING_SICK);
    }

    #[test]
    fn translation_matches_the_rule() {
        let mut datalog_rules = rules![
            violates(Attack::ID, X, Y, attack::NOT_A_CREATURE)
                <- candidate(Attack::ID, X, Y), !has(X, creature),
                   !waived(Attack::ID, X, Y, attack::NOT_A_CREATURE);
            violates(Attack::ID, X, Y, attack::TAPPED)
                <- candidate(Attack::ID, X, Y), has(X, tapped),
                   !waived(Attack::ID, X, Y, attack::TAPPED);
            violates(Attack::ID, X, Y, attack::SUMMONING_SICK)
                <- candidate(Attack::ID, X, Y), has(X, summoning_sick),
                   !waived(Attack::ID, X, Y, attack::SUMMONING_SICK)
        ];
        let atom = |rel: &'static str, terms: Vec<frogmyr::Term>| frogmyr::Atom {
            rel: frogmyr::Rel(rel),
            terms,
        };
        let event = frogmyr::Term::Val(frogmyr::Value::from(events::Attack::ID));
        let id = frogmyr::Term::Val(frogmyr::Value::from(attack::NOT_CONTROLLED));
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
            body: body(frogmyr::Literal::Neg(atom(
                "has",
                vec![
                    frogmyr::Term::Var(datalog::Solver::X_VAR),
                    frogmyr::Term::Val(frogmyr::Value::Sym("on_battlefield")),
                ],
            ))),
        });
        let holds = atom(
            "holds_0",
            vec![
                frogmyr::Term::Var(datalog::Solver::X_VAR),
                frogmyr::Term::Var(datalog::Solver::Y_VAR),
            ],
        );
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
            body: body(frogmyr::Literal::Neg(holds.clone())),
        });
        datalog_rules.push(frogmyr::Rule {
            head: holds,
            body: vec![
                frogmyr::Literal::Pos(atom(
                    "candidate",
                    vec![
                        event,
                        frogmyr::Term::Var(datalog::Solver::X_VAR),
                        frogmyr::Term::Var(datalog::Solver::Y_VAR),
                    ],
                )),
                frogmyr::Literal::Pos(atom(
                    "controller",
                    vec![
                        frogmyr::Term::Var(datalog::Solver::X_VAR),
                        frogmyr::Term::Var("W"),
                    ],
                )),
                frogmyr::Literal::Pos(atom("active", vec![frogmyr::Term::Var("W")])),
            ],
        });
        assert_datalog!(r508_1a_declare_attackers(), datalog_rules);
    }

    #[test]
    fn production_translation_agrees_with_the_new_path() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, FOREST, TEST_BATTLE_FERVOR])
                .battlefield_tapped([GRIZZLY_BEARS])
                .hand([GRIZZLY_BEARS, WALKING_CORPSE])
                .mana_pool(mana![1, B]),
            P2,
        ]);
        let [corpse] = game.player(p1).cards_in(HAND).exactly::<1>(WALKING_CORPSE)?;
        game.play([p1.cast(corpse).pass_priority(), p2.pass_priority()])?;
        let [first, second] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        let tapped = if game.has::<cards::Tapped>(*first) {
            *first
        } else {
            *second
        };
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Attack {
                attacker: tapped,
                player: p2.id,
            };
            let verdicts =
                cross_checks::assert_translation_matches::assert_new_translation_matches_old(
                    answers, &event, viewer, 5,
                );
            assert!(
                verdicts.iter().any(|(rel, tuple)| {
                    *rel == datalog::Solver::VIOLATES
                        && tuple.last() == Some(&frogmyr::Value::from(attack::TAPPED))
                }),
                "a tapped creature cannot attack"
            );
        })
        .unwrap();
        Ok(())
    }
}
