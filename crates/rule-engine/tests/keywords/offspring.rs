use crate::BATTLEFIELD;
use crate::HAND;
use crate::mana;
use crate::testing::*;

#[test]
fn casting_flowerfoot_swordmaster_with_offspring_paid_creates_a_one_one_copy() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([FLOWERFOOT_SWORDMASTER]).mana_pool(mana![2, W]), P2]);
    let [swordmaster] = game.player(p1).cards_in(HAND).exactly::<1>(FLOWERFOOT_SWORDMASTER)?;
    game.play([p1.cast(swordmaster).accept()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FLOWERFOOT_SWORDMASTER)?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let copies = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(FLOWERFOOT_SWORDMASTER)?;
    assert!(copies.iter().any(|copy| game.pt(*copy) == Some(crate::pt!(1, 1))));
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}

#[test]
fn multiple_instances_of_offspring_each_pay_separately() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([GARY_PARENT]).mana_pool(mana![3, W]), P2]);
    let [parent] = game.player(p1).cards_in(HAND).exactly::<1>(GARY_PARENT)?;
    game.play([p1.cast(parent).decline()])?;
    game.play([p1.accept()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARY_PARENT)?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let copies = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GARY_PARENT)?;
    assert_eq!(
        copies.iter().filter(|copy| game.pt(**copy) == Some(crate::pt!(1, 1))).count(),
        1,
        "702.175b: only the second offspring instance was paid, so one 1/1 copy"
    );
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}
