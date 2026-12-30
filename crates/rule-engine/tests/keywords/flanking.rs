use crate::BATTLEFIELD;
use crate::pt;
use crate::testing::*;
use crate::turns;

const MTENDA_HERDER: Card = Card::from_reference(magic_vocabulary::testing::MTENDA_HERDER);

#[test]
fn flanking_triggers_only_for_the_block_of_this_creature() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([MTENDA_HERDER, GRIZZLY_BEARS]),
        P2.battlefield([GRIZZLY_BEARS, HIGH_GROUND]),
    ]);
    let [herder] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MTENDA_HERDER)?;
    let [bears_attacking] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [bears_blocking] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([herder, bears_attacking]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
        p1.pass_priority(),
        p2.declare_blockers([(bears_blocking, herder), (bears_blocking, bears_attacking)]),
    ])?;

    assert_eq!(game.trigger_sources().len(), 1);
    assert!(game.trigger_sources().contains(&herder.into()));
    assert_eq!(game.pt(bears_blocking), Some(pt!(2, 2)));

    game.pass_priority_all()?;
    game.pass_priority()?;

    assert_eq!(game.pt(bears_blocking), Some(pt!(1, 1)));
    Ok(())
}
