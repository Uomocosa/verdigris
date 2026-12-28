use crate::BATTLEFIELD;
use crate::HAND;
use crate::cards;
use crate::mana;
use crate::testing::*;

#[test]
fn casting_foundry_assembler_by_tapping_artifacts() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([ORNITHOPTER, ORNITHOPTER]).hand([FOUNDRY_ASSEMBLER]).mana_pool(mana![3]),
        P2,
    ]);
    let [assembler] = game.player(p1).cards_in(HAND).exactly::<1>(FOUNDRY_ASSEMBLER)?;
    let [one, two] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ORNITHOPTER)?;
    game.play([p1.cast(assembler)])?;
    game.play([p1.tap([one, two])])?;
    assert_eq!(game.last_rejection(), None);
    assert!(game.stack().has(FOUNDRY_ASSEMBLER));
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    assert!(game.is_tapped(one));
    assert!(game.is_tapped(two));
    Ok(())
}

#[test]
fn casting_foundry_assembler_without_artifacts_pays_full_price() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([FOUNDRY_ASSEMBLER]).mana_pool(mana![5]),
        P2,
    ]);
    let [assembler] = game.player(p1).cards_in(HAND).exactly::<1>(FOUNDRY_ASSEMBLER)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(assembler)])?;
    assert_eq!(game.last_rejection(), None);
    assert!(game.stack().has(FOUNDRY_ASSEMBLER));
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    assert!(!game.is_tapped(bears));
    Ok(())
}

#[test]
fn nonartifact_spell_given_improvise_by_inspiring_statuary_is_paid_by_tapping_an_artifact()
-> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([INSPIRING_STATUARY]).hand([GRIZZLY_BEARS]).mana_pool(mana![G]),
        P2,
    ]);
    let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    let [statuary] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(INSPIRING_STATUARY)?;
    game.play([p1.cast(bears)])?;
    game.play([p1.tap([statuary])])?;
    assert_eq!(game.last_rejection(), None);
    assert!(game.stack().has(GRIZZLY_BEARS));
    assert!(
        game.is_tapped(statuary),
        "702.126a: the statuary improvised the spell"
    );
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    Ok(())
}
