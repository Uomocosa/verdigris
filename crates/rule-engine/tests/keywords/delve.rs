use crate::HAND;
use crate::actions;
use crate::cards;
use crate::mana;
use crate::testing::*;
use crate::{EXILE, GRAVEYARD};

#[test]
fn casting_treasure_cruise_exiling_seven_cards_pays_only_its_blue_mana() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([TREASURE_CRUISE])
            .graveyard([
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ])
            .mana_pool(mana![U]),
        P2,
    ]);
    let [cruise] = game.player(p1).cards_in(HAND).exactly::<1>(TREASURE_CRUISE)?;
    let bears = game.player(p1).cards_in(GRAVEYARD).exactly::<7>(GRIZZLY_BEARS)?;
    game.play([p1.cast(cruise)])?;
    game.play([p1.exile(bears)])?;
    game.play([p1.arrange_graveyard(bears)])?;
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    game.player(p1).cards_in(EXILE).exactly::<7>(GRIZZLY_BEARS)?;
    game.player(p1).cards_in(GRAVEYARD).exactly::<0>(GRIZZLY_BEARS)?;
    assert!(game.stack().has(TREASURE_CRUISE));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.expect([P1
        .hand([GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .exile([GRIZZLY_BEARS; 7])
        .graveyard([TREASURE_CRUISE])
        .mana_pool(cards::ManaPool::EMPTY)])?;
    Ok(())
}

#[test]
fn casting_treasure_cruise_with_too_few_cards_to_exile_cannot_pay() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.hand([TREASURE_CRUISE])
            .graveyard([GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS])
            .mana_pool(mana![U]),
        P2,
    ]);
    let [cruise] = game.player(p1).cards_in(HAND).exactly::<1>(TREASURE_CRUISE)?;
    let bears = game.player(p1).cards_in(GRAVEYARD).exactly::<3>(GRIZZLY_BEARS)?;
    game.play([p1.cast(cruise)])?;
    let err = game.play([p1.exile(bears)]).unwrap_err();
    let [cruise_back] = game.player(p1).cards_in(HAND).exactly::<1>(TREASURE_CRUISE)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotPay {
            spell: cruise_back.into()
        })
    );
    assert_eq!(game.mana_pool(p1), mana![U]);
    Ok(())
}

#[test]
fn spell_given_delve_by_teval_is_paid_by_exiling_a_graveyard_card() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([TEVAL_ARBITER_OF_VIRTUE])
            .hand([GRIZZLY_BEARS])
            .graveyard([LIGHTNING_BOLT])
            .mana_pool(mana![G]),
        P2,
    ]);
    let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    let [bolt] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(LIGHTNING_BOLT)?;
    game.play([p1.cast(bears)])?;
    game.play([p1.exile([bolt])])?;
    assert_eq!(game.last_rejection(), None);
    assert!(game.stack().has(GRIZZLY_BEARS));
    game.player(p1).cards_in(EXILE).exactly::<1>(LIGHTNING_BOLT)?;
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    Ok(())
}
