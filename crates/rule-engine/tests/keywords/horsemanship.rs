use crate::BATTLEFIELD;
use crate::actions;
use crate::rules;
use crate::testing::*;
use crate::turns;
use magic_vocabulary::keywords::horsemanship;

#[test]
fn a_creature_without_horsemanship_cannot_block_a_creature_with_horsemanship() -> TestResult {
    const WEI_ELITE_COMPANIONS: Card =
        Card::from_reference(magic_vocabulary::testing::WEI_ELITE_COMPANIONS);
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([WEI_ELITE_COMPANIONS]),
        P2.battlefield([GRIZZLY_BEARS, WEI_ELITE_COMPANIONS]),
    ]);
    let [companions] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WEI_ELITE_COMPANIONS)?;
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
