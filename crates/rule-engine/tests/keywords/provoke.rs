use crate::BATTLEFIELD;
use crate::actions;
use crate::rules;
use crate::testing::*;
use crate::turns;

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
