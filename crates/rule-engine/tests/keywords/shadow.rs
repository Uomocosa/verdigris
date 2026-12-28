use crate::BATTLEFIELD;
use crate::actions;
use crate::keywords;
use crate::rules;
use crate::testing::*;
use crate::turns;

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
