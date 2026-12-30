use crate::actions;
use crate::cost;
use crate::mana;
use crate::stack;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD, HAND};
use magic_vocabulary::terms;

#[test]
fn explosive_derailment_with_one_mode_pays_that_modes_cost_and_deals_four_damage() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([EXPLOSIVE_DERAILMENT]).mana_pool(mana![2, R]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [derailment] = game.player(p1).cards_in(HAND).exactly::<1>(EXPLOSIVE_DERAILMENT)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(derailment).choose_modes(&[0])])?;
    let [on_stack] = game.stack().exactly::<1>(EXPLOSIVE_DERAILMENT)?;
    let additional = game
        .get::<stack::CastWithAdditionalCosts>(on_stack)
        .expect("702.172a: choosing the first mode records its spree cost as paid");
    assert_eq!(
        additional.paid,
        vec![(terms::KeywordId("702.172a/spree"), 0)]
    );
    assert_eq!(additional.mana, cost![2]);
    game.play([
        TestPlayerActions::of(p1).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    assert!(game.moved(bears).to(GRAVEYARD).of(p2));
    assert_eq!(game.mana_pool(p1), mana![]);
    assert!(game.moved(derailment).to(GRAVEYARD).of(p1));
    Ok(())
}

#[test]
fn explosive_derailment_with_both_modes_pays_both_modes_costs_and_destroys_the_artifact()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([EXPLOSIVE_DERAILMENT]).mana_pool(mana![4, R]),
        P2.battlefield([GRIZZLY_BEARS, BONESPLITTER]),
    ]);
    let [derailment] = game.player(p1).cards_in(HAND).exactly::<1>(EXPLOSIVE_DERAILMENT)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [splitter] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(BONESPLITTER)?;
    game.play([p1.cast(derailment).choose_modes(&[0, 1])])?;
    let [on_stack] = game.stack().exactly::<1>(EXPLOSIVE_DERAILMENT)?;
    let additional = game
        .get::<stack::CastWithAdditionalCosts>(on_stack)
        .expect("702.172a: choosing both modes records each spree cost as paid");
    assert_eq!(
        additional.paid,
        vec![
            (terms::KeywordId("702.172a/spree"), 0),
            (terms::KeywordId("702.172a/spree"), 0),
        ]
    );
    assert_eq!(additional.mana, cost![4]);
    game.play([
        TestPlayerActions::of(p1).targeting(bears).targeting(splitter).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    assert!(game.moved(bears).to(GRAVEYARD).of(p2));
    assert!(game.moved(splitter).to(GRAVEYARD).of(p2));
    assert_eq!(game.mana_pool(p1), mana![]);
    assert!(game.moved(derailment).to(GRAVEYARD).of(p1));
    Ok(())
}

#[test]
fn explosive_derailment_without_mana_for_the_chosen_modes_returns_the_cast() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([EXPLOSIVE_DERAILMENT]).mana_pool(mana![2, R]),
        P2.battlefield([GRIZZLY_BEARS, BONESPLITTER]),
    ]);
    let [derailment] = game.player(p1).cards_in(HAND).exactly::<1>(EXPLOSIVE_DERAILMENT)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [splitter] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(BONESPLITTER)?;
    let err = game
        .play([p1.cast(derailment).choose_modes(&[0, 1]).targeting(bears).targeting(splitter)])
        .unwrap_err();
    let [back] = game.player(p1).cards_in(HAND).exactly::<1>(EXPLOSIVE_DERAILMENT)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotPay { spell: back.into() }),
        "601.2h/732.1: a cast whose spree costs cannot be paid is returned whole"
    );
    assert!(game.card(back).is_in(HAND).of(p1));
    assert_eq!(game.mana_pool(p1), mana![2, R]);
    assert!(game.card(bears).is_in(BATTLEFIELD).of(p2));
    assert!(game.card(splitter).is_in(BATTLEFIELD).of(p2));
    game.play([
        p1.cast(back).choose_modes(&[0]).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    assert!(game.moved(bears).to(GRAVEYARD).of(p2));
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}

#[test]
fn explosive_derailment_with_no_modes_chosen_is_refused() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([EXPLOSIVE_DERAILMENT]).mana_pool(mana![2, R]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [derailment] = game.player(p1).cards_in(HAND).exactly::<1>(EXPLOSIVE_DERAILMENT)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let err = game.play([p1.cast(derailment).choose_modes(&[])]).unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::InvalidChoice {
            player: p1.id,
            why: actions::ChoiceWhy::TooFew { min: 1 }
        }),
        "702.172a: spree means choose one or more modes, so zero modes is refused"
    );
    game.play([
        TestPlayerActions::of(p1).choose_modes(&[0]).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    assert!(game.moved(bears).to(GRAVEYARD).of(p2));
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}
