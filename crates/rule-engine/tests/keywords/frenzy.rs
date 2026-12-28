use crate::BATTLEFIELD;
use crate::pt;
use crate::testing::*;
use crate::turns;

#[test]
fn frenzy_creature_gets_bonus_when_unblocked() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([FRENZY_SLIVER]), P2]);
    let [sliver] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FRENZY_SLIVER)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([sliver]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    assert!(game.trigger_sources().contains(&sliver.into()));
    assert_eq!(game.pt(sliver), Some(pt!(1, 1)));

    game.pass_priority_all()?;
    game.pass_priority()?;
    assert_eq!(game.pt(sliver), Some(pt!(2, 1)));
    Ok(())
}
