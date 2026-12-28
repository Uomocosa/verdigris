use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, GRAVEYARD};

#[test]
fn stinkweed_imp_destroys_the_creature_it_damages_in_combat() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([STINKWEED_IMP]),
        P2.battlefield([WIND_DRAKE]),
    ]);
    let [imp] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(STINKWEED_IMP)?;
    let [drake] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([imp]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
        p1.pass_priority(),
        p2.declare_blockers([(drake, imp)]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    assert!(game.moved(drake).to(GRAVEYARD).of(p2));
    Ok(())
}
