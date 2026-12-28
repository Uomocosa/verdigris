use crate::BATTLEFIELD;
use crate::HAND;
use crate::mana;
use crate::testing::*;

#[test]
fn casting_burst_lightning_kicked_deals_four_damage() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([BURST_LIGHTNING]).mana_pool(mana![4, R]), P2]);
    let [burst] = game.player(p1).cards_in(HAND).exactly::<1>(BURST_LIGHTNING)?;
    game.play([p1.cast(burst).accept()])?;
    game.play([
        TestPlayerActions::of(p1).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(game.life(p2), 16);
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}

#[test]
fn casting_burst_lightning_without_kicker_deals_two_damage() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([BURST_LIGHTNING]).mana_pool(mana![4, R]), P2]);
    let [burst] = game.player(p1).cards_in(HAND).exactly::<1>(BURST_LIGHTNING)?;
    game.play([p1.cast(burst).decline()])?;
    game.play([
        TestPlayerActions::of(p1).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(game.life(p2), 18);
    assert_eq!(game.mana_pool(p1), mana![4]);
    Ok(())
}

#[test]
fn casting_gary_burst_kicked_with_its_second_kicker_deals_four() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([GARY_BURST]).mana_pool(mana![2, R]), P2]);
    let [burst] = game.player(p1).cards_in(HAND).exactly::<1>(GARY_BURST)?;
    game.play([p1.cast(burst).decline()])?;
    game.play([p1.accept()])?;
    game.play([
        TestPlayerActions::of(p1).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(game.life(p2), 16, "702.33d: kicked with its second kicker");
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}

#[test]
fn casting_gary_lightkeeper_kicked_once_with_its_second_kicker_gains_two_life() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([GARY_LIGHTKEEPER]).mana_pool(mana![5, W]), P2]);
    let [keeper] = game.player(p1).cards_in(HAND).exactly::<1>(GARY_LIGHTKEEPER)?;
    game.play([p1.cast(keeper).decline()])?;
    game.play([p1.accept()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARY_LIGHTKEEPER)?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(
        game.life(p1),
        22,
        "702.33d: kicked once, with its second kicker"
    );
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}
