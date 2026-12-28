use crate::BATTLEFIELD;
use crate::HAND;
use crate::actions;
use crate::cards;
use crate::keywords;
use crate::rules;
use crate::testing::*;
use crate::turns;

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
fn grizzly_bears_with_jump_cannot_be_blocked_by_a_creature_without_flying_or_reach() -> TestResult {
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
