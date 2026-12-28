use bevy::prelude::{MessageReader, MessageWriter};

use crate::Attempt;
use crate::Game;
use crate::actions;
use crate::datalog;
use crate::declarations;
use crate::events;

/// 509.1a The defending player chooses which creatures they control, if any, will block. The chosen
/// creatures must be untapped and they can’t also be battles. For each of the chosen creatures, the
/// defending player chooses one creature for it to block that’s attacking that player, a
/// planeswalker they control, or a battle they protect.
///
/// # See also
///
/// 509.1c The defending player checks each creature they control to see whether it’s affected by
/// any requirements (effects that say a creature must block, or that it must block if some
/// condition is met). If the number of requirements that are being obeyed is fewer than the maximum
/// possible number of requirements that could be obeyed without disobeying any restrictions, the
/// declaration of blockers is illegal. If a creature can’t block unless a player pays a cost, that
/// player is not required to pay that cost, even if blocking with that creature would increase the
/// number of requirements being obeyed. If a requirement that says a creature blocks if able during
/// a certain turn refers to a turn with multiple combat phases, the creature blocks if able during
/// each declare blockers step in that turn.
///
/// # Notes
///
/// A requirement naming one attacker (702.39a provoke, `MustBlock`) is obeyed only by
/// blocking that attacker: `validate_blockers` rejects `Why::Required` when the creature
/// blocks a different attacker, or does not block, while it could legally block the named
/// attacker (509.1c: “the maximum possible number of requirements that could be obeyed”).
/// Blanket `Must` requirements keep the must-block-something check (`can_block_something`).
/// Counting several simultaneous requirements against each other (509.1c’s maximum) is not
/// modelled beyond the per-creature named-attacker check.
///
/// 702.9b A creature with flying can’t be blocked except by creatures with flying and/or reach. A
/// creature with flying can block a creature with or without flying. (See rule 509, “Declare
/// Blockers Step,” and rule 702.17, “Reach.”)
///
/// 702.17b A creature with flying can’t be blocked except by creatures with flying and/or reach.
/// (See rule 509, “Declare Blockers Step,” and rule 702.9, “Flying.”)
///
/// 702.28b A creature with shadow can’t be blocked by creatures without shadow, and a creature
/// without shadow can’t be blocked by creatures with shadow. (See rule 509, “Declare Blockers
/// Step.”)
pub fn r509_1a_declare_blockers(
    mut actions: MessageReader<actions::PlayerAction>,
    mut rejected: MessageWriter<actions::Rejected>,
    mut declared: MessageWriter<Attempt<events::DeclareBlocker>>,
    game: Game,
    answers: datalog::Answers,
) {
    for action in actions.read() {
        let actions::Action::DeclareBlockers(assignments) = &action.action else {
            continue;
        };
        if let Err(why) = declarations::Declarations::validate_blockers(
            &answers,
            &game,
            action.player,
            assignments,
        ) {
            rejected.write(actions::Rejected::CannotBlock {
                assignments: assignments.clone(),
                why,
            });
            continue;
        }
        for assignment in assignments {
            declared.write(Attempt(events::DeclareBlocker {
                blocker: assignment.blocker,
                attacker: assignment.attacker,
                player: action.player,
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::actions;
    use crate::cards;
    use crate::datalog;
    use crate::events;
    use crate::keywords;
    use crate::mana;
    use crate::restrictions;
    use crate::rules;
    use crate::testing::*;
    use crate::turns;
    use vocabulary::keywords::fear;
    use vocabulary::keywords::horsemanship;
    use vocabulary::keywords::intimidate;
    use vocabulary::keywords::landwalk;
    use vocabulary::keywords::protection;

    #[test]
    fn a_tapped_creature_cannot_be_declared_as_a_blocker() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS]),
            P2.battlefield_tapped([GRIZZLY_BEARS]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])?;

        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;
        let assignments = vec![actions::BlockAssignment {
            blocker: bears.into(),
            attacker: rats.into(),
        }];

        game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments,
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears.into()),
                    why: rules::Why::Restriction(events::declare_blocker::TAPPED),
                }],
            })
        );
        assert!(!game.is_blocking(bears));
        Ok(())
    }

    #[test]
    fn a_creature_that_waives_untapped_can_block_while_tapped() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS]),
            P2.battlefield_tapped([TEST_TAPPED_SENTRY]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [sentry] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TEST_TAPPED_SENTRY)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])?;

        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.declare_blockers([(sentry, rats)])])?;

        assert!(game.is_blocking(sentry));
        Ok(())
    }

    #[test]
    fn a_creature_that_is_not_attacking_cannot_be_blocked() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS, GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])?;

        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;
        assert!(!game.is_attacking(bears_1));
        let assignments = vec![actions::BlockAssignment {
            blocker: bears_2.into(),
            attacker: bears_1.into(),
        }];

        game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments,
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears_1.into()),
                    why: rules::Why::NotAttacking,
                }],
            })
        );
        Ok(())
    }

    #[test]
    fn a_creature_without_flying_or_reach_cannot_block_a_flyer() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WIND_DRAKE]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([drake]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;
        let assignments = vec![actions::BlockAssignment {
            blocker: bears.into(),
            attacker: drake.into(),
        }];

        game.app.update();
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert!(legal.blocks.contains(&(
            actions::BlockAssignment {
                blocker: bears.into(),
                attacker: drake.into()
            },
            rules::Legality::Illegal(vec![rules::Why::Restriction(keywords::flying::BLOCKERS)])
        )));
        game.assert_legal_actions_agree()?;

        game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments,
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears.into()),
                    why: rules::Why::Restriction(keywords::flying::BLOCKERS),
                }],
            })
        );
        assert!(!game.is_blocking(bears));

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TEST_FLYING_REACH]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [skimmer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_FLYING_REACH)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([skimmer]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;
        let assignments = vec![actions::BlockAssignment {
            blocker: bears.into(),
            attacker: skimmer.into(),
        }];

        game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments,
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears.into()),
                    why: rules::Why::Restriction(keywords::flying::BLOCKERS),
                }],
            })
        );
        assert!(!game.is_blocking(bears));
        Ok(())
    }

    #[test]
    fn grizzly_bears_with_jump_cannot_be_blocked_by_a_creature_without_flying_or_reach()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([JUMP]).battlefield([GRIZZLY_BEARS, TUNDRA]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [jump] = game.player(p1).cards_in(HAND).exactly::<1>(JUMP)?;
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [tundra] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TUNDRA)?;
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears_1]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([
            p1.activate_ability(tundra.mana_ability(cards::ManaType::from(cards::Color::Blue)))
                .cast(jump)
                .targeting(bears_1)
                .pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.pass_priority()])?;
        let assignments = vec![actions::BlockAssignment {
            blocker: bears_2.into(),
            attacker: bears_1.into(),
        }];

        game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments,
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears_2.into()),
                    why: rules::Why::Restriction(keywords::flying::BLOCKERS),
                }],
            })
        );
        assert!(!game.is_blocking(bears_2));
        Ok(())
    }

    #[test]
    fn a_creature_that_must_block_cannot_be_left_out_of_the_declaration() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([IRON_GOLEM]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [golem] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(IRON_GOLEM)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;

        game.act(p2, actions::Action::DeclareBlockers(vec![]))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments: vec![],
                why: vec![actions::DeclarationWhy {
                    creature: Some(golem.into()),
                    why: rules::Why::Required,
                }],
            })
        );
        assert!(!game.is_blocking(golem));

        game.play([p2.declare_blockers([(golem, bears)])])?;
        assert!(game.is_blocking(golem));
        Ok(())
    }

    #[test]
    fn a_static_must_block_grant_forces_a_block() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, TEST_TAUNTING_FIELD]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears_1]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;

        game.act(p2, actions::Action::DeclareBlockers(vec![]))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments: vec![],
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears_2.into()),
                    why: rules::Why::Required,
                }],
            })
        );
        assert!(!game.is_blocking(bears_2));

        game.play([p2.declare_blockers([(bears_2, bears_1)])])?;
        assert!(game.is_blocking(bears_2));
        Ok(())
    }

    #[test]
    fn a_static_must_block_rule_answer_forces_a_block() -> TestResult {
        use bevy::ecs::system::RunSystemOnce;

        use crate::rules;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, TEST_LURE_OF_BATTLE]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears_1]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;

        game.act(p2, actions::Action::DeclareBlockers(vec![]))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments: vec![],
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears_2.into()),
                    why: rules::Why::Required,
                }],
            })
        );
        assert!(!game.is_blocking(bears_2));

        game.play([p2.declare_blockers([(bears_2, bears_1)])])?;
        assert!(game.is_blocking(bears_2));
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                assert!(answers.rules.required::<events::DeclareBlocker>(bears_2.into()));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_static_flying_loss_allows_a_ground_creature_to_block() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WIND_DRAKE]),
            P2.battlefield([GRIZZLY_BEARS, TEST_GROUNDING_MIST]),
        ]);
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([drake]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.declare_blockers([(bears, drake)])])?;

        assert!(game.is_blocking(bears));
        Ok(())
    }

    #[test]
    fn creatures_with_power_two_or_less_cannot_block_under_timid_field() -> TestResult {
        const BOGGART_BRUTE: Card = Card::from_reference(vocabulary::testing::BOGGART_BRUTE);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS]),
            P2.battlefield([GRIZZLY_BEARS, WATCHWOLF, MOGG_FLUNKIES, TEST_TIMID_FIELD]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [wolf] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
        let [flunkies] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(MOGG_FLUNKIES)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;
        let assignments = vec![actions::BlockAssignment {
            blocker: bears.into(),
            attacker: rats.into(),
        }];

        game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments,
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears.into()),
                    why: rules::Why::Restriction(
                        TEST_TIMID_FIELD.restriction::<events::DeclareBlocker>().unwrap(),
                    ),
                }],
            })
        );
        assert!(!game.is_blocking(bears));

        let assignments = vec![actions::BlockAssignment {
            blocker: flunkies.into(),
            attacker: rats.into(),
        }];
        game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments,
                why: vec![actions::DeclarationWhy {
                    creature: None,
                    why: rules::Why::Restriction(
                        MOGG_FLUNKIES.restriction::<events::DeclareBlockers>().unwrap(),
                    ),
                }],
            })
        );
        assert!(!game.is_blocking(flunkies));

        game.play([p2.declare_blockers([(flunkies, rats), (wolf, rats)])])?;
        assert!(game.is_blocking(flunkies));
        assert!(game.is_blocking(wolf));

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BOGGART_BRUTE]),
            P2.battlefield([GRIZZLY_BEARS, WATCHWOLF]),
        ]);
        let [brute] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BOGGART_BRUTE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [wolf] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([brute]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;
        let assignments = vec![actions::BlockAssignment {
            blocker: bears.into(),
            attacker: brute.into(),
        }];
        game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments,
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears.into()),
                    why: rules::Why::Restriction(keywords::menace::BLOCKERS),
                }],
            }),
            "menace: one creature cannot block"
        );
        assert!(!game.is_blocking(bears));

        game.play([p2.declare_blockers([(bears, brute), (wolf, brute)])])?;
        assert!(game.is_blocking(bears));
        assert!(game.is_blocking(wolf));
        Ok(())
    }

    #[test]
    fn unleash_creature_cant_block_while_it_has_a_plus_one_counter() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([BATTLEGROWTH]).mana_pool(mana![G]),
            P2.battlefield([GORE_HOUSE_CHAINWALKER]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [chainwalker] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GORE_HOUSE_CHAINWALKER)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([
            p1.pass_priority(),
            p2.declare_blockers([(chainwalker, bears)]),
        ])?;
        assert!(game.is_blocking(chainwalker));

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([BATTLEGROWTH]).mana_pool(mana![G]),
            P2.battlefield([GORE_HOUSE_CHAINWALKER]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [chainwalker] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GORE_HOUSE_CHAINWALKER)?;
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(BATTLEGROWTH)?;
        game.play([
            p1.cast(growth).targeting(chainwalker).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;
        let assignments = vec![actions::BlockAssignment {
            blocker: chainwalker.into(),
            attacker: bears.into(),
        }];
        game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments,
                why: vec![actions::DeclarationWhy {
                    creature: Some(chainwalker.into()),
                    why: rules::Why::Restriction(keywords::unleash::CANT_BLOCK),
                }],
            })
        );
        assert!(!game.is_blocking(chainwalker));
        Ok(())
    }

    #[test]
    fn flying_blockers_cannot_block_ground_attackers_under_sky_court() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS]),
            P2.battlefield([WIND_DRAKE, GRIZZLY_BEARS, TEST_SKY_COURT]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [drake] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;
        let assignments = vec![actions::BlockAssignment {
            blocker: drake.into(),
            attacker: rats.into(),
        }];

        game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments,
                why: vec![actions::DeclarationWhy {
                    creature: Some(drake.into()),
                    why: rules::Why::Restriction(
                        TEST_SKY_COURT.restriction::<events::DeclareBlocker>().unwrap(),
                    ),
                }],
            })
        );
        assert!(!game.is_blocking(drake));

        game.play([p2.declare_blockers([(bears, rats)])])?;
        assert!(game.is_blocking(bears));
        Ok(())
    }

    #[test]
    fn an_attacker_that_waives_flying_can_be_blocked_by_a_non_flier() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TEST_LOW_SKIMMER]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [skimmer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_LOW_SKIMMER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([skimmer]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
            p2.declare_blockers([(bears, skimmer)]),
        ])?;

        assert!(game.is_blocking(bears));
        Ok(())
    }

    #[test]
    fn a_creature_controlled_by_the_attacker_cannot_block() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS, GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;
        let assignments = vec![actions::BlockAssignment {
            blocker: bears_1.into(),
            attacker: rats.into(),
        }];

        game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments,
                why: vec![
                    actions::DeclarationWhy {
                        creature: Some(bears_1.into()),
                        why: rules::Why::NotYours,
                    },
                    actions::DeclarationWhy {
                        creature: Some(bears_1.into()),
                        why: rules::Why::Restriction(events::declare_blocker::NOT_CONTROLLED),
                    },
                ],
            })
        );
        assert!(!game.is_blocking(bears_1));

        game.read_rules(|answers, _legal| {
            let event = events::DeclareBlocker {
                blocker: *bears_1,
                attacker: *rats,
                player: p2.id,
            };
            let restriction = restrictions::r509_1a_declare_blockers::r509_1a_declare_blockers()
                .into_iter()
                .find(|restriction| restriction.id == events::declare_blocker::NOT_CONTROLLED)
                .unwrap();
            assert!(
                !answers.rules.eval(&restriction.condition.bind(&event), &event, None),
                "509.1a: the defending player cannot declare a blocker they do not control"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn a_creature_without_shadow_cannot_block_a_creature_with_shadow() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([DAUTHI_MARAUDER]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [marauder] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DAUTHI_MARAUDER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([marauder]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;
        let assignments = vec![actions::BlockAssignment {
            blocker: bears.into(),
            attacker: marauder.into(),
        }];

        game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments,
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears.into()),
                    why: rules::Why::Restriction(keywords::shadow::CANT_BE_BLOCKED_WITHOUT_SHADOW),
                }],
            })
        );
        assert!(!game.is_blocking(bears));
        Ok(())
    }

    #[test]
    fn a_creature_with_shadow_cannot_block_a_creature_without_shadow() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([DAUTHI_MARAUDER]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [marauder] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DAUTHI_MARAUDER)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;
        let assignments = vec![actions::BlockAssignment {
            blocker: marauder.into(),
            attacker: bears.into(),
        }];

        game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments,
                why: vec![actions::DeclarationWhy {
                    creature: Some(marauder.into()),
                    why: rules::Why::Restriction(keywords::shadow::CANT_BLOCK_WITHOUT_SHADOW),
                }],
            })
        );
        assert!(!game.is_blocking(marauder));
        Ok(())
    }

    #[test]
    fn a_creature_without_horsemanship_cannot_block_a_creature_with_horsemanship() -> TestResult {
        const WEI_ELITE_COMPANIONS: Card =
            Card::from_reference(vocabulary::testing::WEI_ELITE_COMPANIONS);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WEI_ELITE_COMPANIONS]),
            P2.battlefield([GRIZZLY_BEARS, WEI_ELITE_COMPANIONS]),
        ]);
        let [companions] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WEI_ELITE_COMPANIONS)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [companions_blocking] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WEI_ELITE_COMPANIONS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([companions]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;
        let assignments = vec![actions::BlockAssignment {
            blocker: bears.into(),
            attacker: companions.into(),
        }];

        game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments,
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears.into()),
                    why: rules::Why::Restriction(horsemanship::BLOCKERS),
                }],
            })
        );
        assert!(!game.is_blocking(bears));

        game.act(
            p2,
            actions::Action::DeclareBlockers(vec![actions::BlockAssignment {
                blocker: companions_blocking.into(),
                attacker: companions.into(),
            }]),
        )?;
        assert!(game.is_blocking(companions_blocking));
        Ok(())
    }

    #[test]
    fn a_nonartifact_nonblack_creature_cannot_block_a_creature_with_fear() -> TestResult {
        const RAZORTOOTH_RATS: Card = Card::from_reference(vocabulary::testing::RAZORTOOTH_RATS);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([RAZORTOOTH_RATS]),
            P2.battlefield([GRIZZLY_BEARS, DARKSTEEL_MYR, TYPHOID_RATS]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RAZORTOOTH_RATS)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [darksteel_myr] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DARKSTEEL_MYR)?;
        let [typhoid_rats] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;
        let assignments = vec![actions::BlockAssignment {
            blocker: bears.into(),
            attacker: rats.into(),
        }];

        game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments,
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears.into()),
                    why: rules::Why::Restriction(fear::BLOCKERS),
                }],
            })
        );
        assert!(!game.is_blocking(bears));

        game.play([p2.declare_blockers([(darksteel_myr, rats), (typhoid_rats, rats)])])?;
        assert!(game.is_blocking(darksteel_myr));
        assert!(game.is_blocking(typhoid_rats));
        Ok(())
    }

    #[test]
    fn a_black_creature_cannot_block_a_creature_with_protection_from_black() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WHITE_KNIGHT]),
            P2.battlefield([WALKING_CORPSE, GRIZZLY_BEARS, SILENT_SKIMMER]),
        ]);
        let [knight] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WHITE_KNIGHT)?;
        let [corpse] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [skimmer] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(SILENT_SKIMMER)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([knight]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;
        let assignments = vec![actions::BlockAssignment {
            blocker: corpse.into(),
            attacker: knight.into(),
        }];

        game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments,
                why: vec![actions::DeclarationWhy {
                    creature: Some(corpse.into()),
                    why: rules::Why::Restriction(protection::CANT_BE_BLOCKED),
                }],
            })
        );
        assert!(!game.is_blocking(corpse));

        game.play([p2.declare_blockers([(bears, knight), (skimmer, knight)])])?;
        assert!(game.is_blocking(bears));
        assert!(game.is_blocking(skimmer));
        Ok(())
    }

    #[test]
    fn a_creature_that_does_not_share_a_color_cannot_block_a_creature_with_intimidate() -> TestResult
    {
        const SPECTRAL_RIDER: Card = Card::from_reference(vocabulary::testing::SPECTRAL_RIDER);
        const VAMPIRE_CUTTHROAT: Card =
            Card::from_reference(vocabulary::testing::VAMPIRE_CUTTHROAT);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SPECTRAL_RIDER]),
            P2.battlefield([GRIZZLY_BEARS, DARKSTEEL_MYR, WATCHWOLF]),
        ]);
        let [rider] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SPECTRAL_RIDER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [darksteel_myr] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DARKSTEEL_MYR)?;
        let [watchwolf] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rider]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;
        let assignments = vec![actions::BlockAssignment {
            blocker: bears.into(),
            attacker: rider.into(),
        }];

        game.app.update();
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert!(legal.blocks.contains(&(
            actions::BlockAssignment {
                blocker: bears.into(),
                attacker: rider.into()
            },
            rules::Legality::Illegal(vec![rules::Why::Restriction(intimidate::BLOCKERS)])
        )));
        game.assert_legal_actions_agree()?;

        game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments,
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears.into()),
                    why: rules::Why::Restriction(intimidate::BLOCKERS),
                }],
            })
        );
        assert!(!game.is_blocking(bears));

        game.play([p2.declare_blockers([(darksteel_myr, rider), (watchwolf, rider)])])?;
        assert!(game.is_blocking(darksteel_myr));
        assert!(game.is_blocking(watchwolf));

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([VAMPIRE_CUTTHROAT]),
            P2.battlefield([GRIZZLY_BEARS, TYPHOID_RATS, DARKSTEEL_MYR]),
        ]);
        let [cutthroat] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(VAMPIRE_CUTTHROAT)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [rats] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [myr] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DARKSTEEL_MYR)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([cutthroat]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;
        let assignments = vec![actions::BlockAssignment {
            blocker: bears.into(),
            attacker: cutthroat.into(),
        }];

        game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments,
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears.into()),
                    why: rules::Why::Restriction(keywords::skulk::BLOCKERS),
                }],
            })
        );
        assert!(!game.is_blocking(bears));

        game.play([p2.declare_blockers([(rats, cutthroat), (myr, cutthroat)])])?;
        assert!(game.is_blocking(rats));
        assert!(game.is_blocking(myr));
        game.assert_legal_actions_agree()?;
        Ok(())
    }

    #[test]
    fn a_creature_with_swampwalk_cannot_be_blocked_while_the_defending_player_controls_a_swamp()
    -> TestResult {
        const BOG_WRAITH: Card = Card::from_reference(vocabulary::testing::BOG_WRAITH);
        const SWAMP: Card = Card::from_reference(vocabulary::testing::SWAMP);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BOG_WRAITH, SWAMP]),
            P2.battlefield([GRIZZLY_BEARS, SWAMP]),
        ]);
        let [wraith] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BOG_WRAITH)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([wraith]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;
        let assignments = vec![actions::BlockAssignment {
            blocker: bears.into(),
            attacker: wraith.into(),
        }];

        game.app.update();
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert!(legal.blocks.contains(&(
            actions::BlockAssignment {
                blocker: bears.into(),
                attacker: wraith.into()
            },
            rules::Legality::Illegal(vec![rules::Why::Restriction(landwalk::BLOCKERS)])
        )));
        game.assert_legal_actions_agree()?;

        game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments,
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears.into()),
                    why: rules::Why::Restriction(landwalk::BLOCKERS),
                }],
            })
        );
        assert!(!game.is_blocking(bears));

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BOG_WRAITH]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [wraith] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BOG_WRAITH)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([wraith]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.declare_blockers([(bears, wraith)])])?;
        assert!(game.is_blocking(bears));
        game.assert_legal_actions_agree()?;
        Ok(())
    }

    #[test]
    fn provoke_untaps_and_requires_the_chosen_creature_to_block() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GOBLIN_GRAPPLER, GRIZZLY_BEARS]),
            P2.battlefield_tapped([GRIZZLY_BEARS]),
        ]);
        let [grappler] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GOBLIN_GRAPPLER)?;
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        assert!(game.is_tapped(bears));
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([grappler, bears_1]),
        ])?;
        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        assert!(
            !game.is_tapped(bears),
            "702.39a: provoke untaps the chosen creature"
        );

        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority()])?;
        game.act(p2, actions::Action::DeclareBlockers(vec![]))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments: vec![],
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears.into()),
                    why: rules::Why::Required,
                }],
            })
        );
        assert!(!game.is_blocking(bears));

        game.act(
            p2,
            actions::Action::DeclareBlockers(vec![actions::BlockAssignment {
                blocker: bears.into(),
                attacker: bears_1.into(),
            }]),
        )?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments: vec![actions::BlockAssignment {
                    blocker: bears.into(),
                    attacker: bears_1.into(),
                }],
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears.into()),
                    why: rules::Why::Required,
                }],
            }),
            "702.39a/509.1c: the provoked creature must block the provoking creature, not another attacker"
        );
        assert!(!game.is_blocking(bears));

        game.play([p2.declare_blockers([(bears, grappler)])])?;
        assert!(game.is_blocking(bears));
        Ok(())
    }
}
