use crate::BATTLEFIELD;
use crate::actions;
use crate::rules;
use crate::testing::*;
use crate::turns;
use magic_vocabulary::keywords::fear;

#[test]
fn a_nonartifact_nonblack_creature_cannot_block_a_creature_with_fear() -> TestResult {
    const RAZORTOOTH_RATS: Card = Card::from_reference(magic_vocabulary::testing::RAZORTOOTH_RATS);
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
