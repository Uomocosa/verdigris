use crate::HAND;
use crate::actions;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD};
use vocabulary::terms;

#[test]
fn casting_wretched_gryff_with_emerge_sacrificing_grizzly_bears_reduces_the_generic_cost()
-> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([WRETCHED_GRYFF]).mana_pool(mana![3, U]),
        P2,
    ]);
    let [gryff] = game.player(p1).cards_in(HAND).exactly::<1>(WRETCHED_GRYFF)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast_in_form(
        gryff,
        terms::CastForm::Alternative(terms::KeywordId("702.119a/emerge"), 0),
    )])?;
    game.play([p1.sacrifice([bears])])?;
    assert_eq!(
        game.last_rejection(),
        None,
        "paying the emerge cost reduced by the sacrificed bears' mana value"
    );
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "{{5}}{{U}} reduced by {{2}} for the sacrificed bears' mana value"
    );
    assert!(game.moved(bears).to(GRAVEYARD).of(p1));
    assert!(game.stack().has(WRETCHED_GRYFF));
    for _ in 0..4 {
        game.pass_priority_all()?;
    }
    assert!(game.moved(gryff).to(BATTLEFIELD).of(p1));
    let [_drawn] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    Ok(())
}

#[test]
fn casting_wretched_gryff_with_emerge_without_enough_mana_returns_it_and_keeps_the_creature()
-> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([WRETCHED_GRYFF]).mana_pool(mana![2, U]),
        P2,
    ]);
    let [gryff] = game.player(p1).cards_in(HAND).exactly::<1>(WRETCHED_GRYFF)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast_in_form(
        gryff,
        terms::CastForm::Alternative(terms::KeywordId("702.119a/emerge"), 0),
    )])?;
    let err = game.play([p1.sacrifice([bears])]).unwrap_err();
    let [gryff_back] = game.player(p1).cards_in(HAND).exactly::<1>(WRETCHED_GRYFF)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotPay {
            spell: gryff_back.into()
        }),
        "601.2h: an unpayable emerge cost returns the cast"
    );
    assert!(game.card(bears).is_in(BATTLEFIELD).of(p1));
    assert_eq!(game.mana_pool(p1), mana![2, U]);
    Ok(())
}

#[test]
fn casting_test_crabomination_with_emerge_from_artifact_sacrificing_an_artifact_reduces_its_cost()
-> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([BONESPLITTER]).hand([TEST_CRABOMINATION]).mana_pool(mana![4, B, B]),
        P2,
    ]);
    let [test_crabomination] = game.player(p1).cards_in(HAND).exactly::<1>(TEST_CRABOMINATION)?;
    let [bonesplitter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BONESPLITTER)?;
    game.play([p1.cast_in_form(
        test_crabomination,
        terms::CastForm::Alternative(terms::KeywordId("702.119b/emerge-from"), 0),
    )])?;
    game.play([p1.sacrifice([bonesplitter])])?;
    assert_eq!(
        game.last_rejection(),
        None,
        "702.119b: paying the emerge from artifact cost reduced by the sacrificed artifact's mana value"
    );
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "{{5}}{{B}}{{B}} reduced by {{1}} for the sacrificed Bonesplitter's mana value"
    );
    assert!(game.moved(bonesplitter).to(GRAVEYARD).of(p1));
    assert!(game.stack().has(TEST_CRABOMINATION));
    for _ in 0..4 {
        game.pass_priority_all()?;
    }
    assert!(game.moved(test_crabomination).to(BATTLEFIELD).of(p1));
    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_CRABOMINATION)?;
    assert_eq!(game.pt(entered), Some(crate::pt!(5, 5)));
    Ok(())
}

#[test]
#[ignore = "known bug: sacrificing a token that copies a card reduces the emerge cost by nothing, because the token's CardDefinition cost is read as {0}; expected: 707.2 (a copy acquires the copied mana cost) with 202.3 (mana value is the total mana in its mana cost), so the reduction is the copied card's mana value; fix: give a copy token the copied definition's cost, or read the copied mana value in sacrificed_cost_of"]
fn casting_wretched_gryff_with_emerge_sacrificing_a_token_copy_reduces_by_the_copied_mana_value()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([FLOWERFOOT_SWORDMASTER, WRETCHED_GRYFF]).mana_pool(mana![7, U]),
        P2,
    ]);
    let [swordmaster] = game.player(p1).cards_in(HAND).exactly::<1>(FLOWERFOOT_SWORDMASTER)?;
    let [gryff] = game.player(p1).cards_in(HAND).exactly::<1>(WRETCHED_GRYFF)?;
    game.play([p1.cast(swordmaster).accept()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let copies = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(FLOWERFOOT_SWORDMASTER)?;
    let token_copy = copies
        .iter()
        .copied()
        .find(|copy| game.pt(*copy) != game.pt(swordmaster))
        .expect("the offspring copy is a new permanent");
    game.play([p1.cast_in_form(
        gryff,
        terms::CastForm::Alternative(terms::KeywordId("702.119a/emerge"), 0),
    )])?;
    game.play([p1.sacrifice([token_copy])])?;
    assert_eq!(
        game.last_rejection(),
        None,
        "702.119a+707.2: a token copying a card has the copied mana cost, so its mana value (202.3) is 1"
    );
    assert_eq!(game.mana_pool(p1), mana![], "{{5}}{{U}} reduced by {{1}}");
    assert!(game.moved(token_copy).to(GRAVEYARD).of(p1));
    assert!(game.stack().has(WRETCHED_GRYFF));
    Ok(())
}
