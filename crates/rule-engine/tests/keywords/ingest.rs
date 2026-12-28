use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, EXILE, LIBRARY};

#[test]
fn ingest_exiles_the_top_card_of_the_damaged_players_library_when_it_resolves() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([CULLING_DRONE]),
        P2.library([GRIZZLY_BEARS, FOREST]),
    ]);
    let [drone] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CULLING_DRONE)?;
    let [bears] = game.player(p2).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([drone]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
    ])?;
    assert_eq!(game.life(p2), 18);
    assert!(game.trigger_sources().contains(&drone.into()));
    game.play([p2.pass_priority()])?;
    assert!(game.moved(bears).to(EXILE).of(p2));
    assert!(game.player(p2).cards_in(LIBRARY).has(FOREST));
    assert!(!game.player(p2).cards_in(LIBRARY).has(GRIZZLY_BEARS));
    Ok(())
}

#[test]
fn ingest_with_an_empty_library_leaves_the_drone_on_the_battlefield() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([CULLING_DRONE]), P2.empty_library()]);
    let [drone] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CULLING_DRONE)?;
    assert_eq!(game.player(p2).cards_in(LIBRARY).count(), 0);
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([drone]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    assert!(game.player(p1).cards_in(BATTLEFIELD).has(CULLING_DRONE));
    assert_eq!(game.player(p2).cards_in(EXILE).count(), 0);
    Ok(())
}
