use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, HAND};

#[test]
fn demonstrate_makes_a_copy_for_you_and_a_copy_for_an_opponent() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([REPLICATION_TECHNIQUE]).mana_pool(mana![4, U]),
        P2.battlefield([FOREST]),
    ]);
    let [technique] = game.player(p1).cards_in(HAND).exactly::<1>(REPLICATION_TECHNIQUE)?;
    let [my_bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [their_forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;

    game.play([
        p1.cast(technique).targeting(my_bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p1.accept()])?;
    game.play([
        p1.accept(),
        TestPlayerActions::of(p1).targeting(my_bears),
        p2.accept(),
        TestPlayerActions::of(p2).targeting(their_forest),
    ])?;
    for _ in 0..8 {
        game.pass_priority_all()?;
    }
    let [_one, _two, _three] = game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(GRIZZLY_BEARS)?;
    let [_real, _token] = game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(FOREST)?;
    Ok(())
}

#[test]
fn demonstrate_declined_copies_nothing() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([REPLICATION_TECHNIQUE]).mana_pool(mana![4, U]),
        P2,
    ]);
    let [technique] = game.player(p1).cards_in(HAND).exactly::<1>(REPLICATION_TECHNIQUE)?;
    let [my_bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([
        p1.cast(technique).targeting(my_bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p1.decline()])?;
    for _ in 0..8 {
        game.pass_priority_all()?;
    }
    let [_real, _token] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
    Ok(())
}
