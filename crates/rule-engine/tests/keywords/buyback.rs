use crate::HAND;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD};

#[test]
fn casting_capsize_with_buyback_returns_it_to_hand_as_it_resolves() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([CAPSIZE]).mana_pool(mana![4, U, U]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [capsize] = game.player(p1).cards_in(HAND).exactly::<1>(CAPSIZE)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(capsize).accept()])?;
    game.play([
        TestPlayerActions::of(p1).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert!(game.moved(bears).to(HAND).of(p2));
    assert!(game.moved(capsize).to(HAND).of(p1));
    assert!(!game.card(capsize).is_in(GRAVEYARD).of(p1));
    Ok(())
}

#[test]
fn casting_capsize_without_buyback_goes_to_the_graveyard() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([CAPSIZE]).mana_pool(mana![4, U, U]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [capsize] = game.player(p1).cards_in(HAND).exactly::<1>(CAPSIZE)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(capsize).decline()])?;
    game.play([
        TestPlayerActions::of(p1).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert!(game.moved(bears).to(HAND).of(p2));
    assert!(game.moved(capsize).to(GRAVEYARD).of(p1));
    assert_eq!(game.mana_pool(p1), mana![3]);
    Ok(())
}

#[test]
fn casting_capsize_with_buyback_that_fizzles_stays_in_the_graveyard() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([CAPSIZE]).mana_pool(mana![4, U, U]),
        P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]).battlefield([GRIZZLY_BEARS]),
    ]);
    let [capsize] = game.player(p1).cards_in(HAND).exactly::<1>(CAPSIZE)?;
    let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.cast(capsize).accept().targeting(bears).pass_priority(),
        p2.cast(bolt).targeting(bears).pass_priority(),
        p1.pass_priority(),
    ])?;
    let [bears_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
    let [bolt_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(LIGHTNING_BOLT)?;
    game.play([p2.arrange_graveyard([bears_buried, bolt_buried])])?;
    assert!(game.stack().has(CAPSIZE));
    for _ in 0..4 {
        game.pass_priority()?;
    }
    assert!(!game.stack().has(CAPSIZE));
    assert!(game.moved(capsize).to(GRAVEYARD).of(p1));
    assert!(!game.moved(capsize).to(HAND).of(p1));
    Ok(())
}
