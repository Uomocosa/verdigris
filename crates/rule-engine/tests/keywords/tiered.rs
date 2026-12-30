use crate::actions;
use crate::cost;
use crate::mana;
use crate::stack;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD, HAND};
use magic_vocabulary::terms;

#[test]
fn thunder_magic_with_the_cheap_mode_pays_only_the_base_cost_and_deals_two_damage() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([THUNDER_MAGIC]).mana_pool(mana![R]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [thunder_magic] = game.player(p1).cards_in(HAND).exactly::<1>(THUNDER_MAGIC)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(thunder_magic).choose_modes(&[0])])?;
    let [on_stack] = game.stack().exactly::<1>(THUNDER_MAGIC)?;
    let additional = game
        .get::<stack::CastWithAdditionalCosts>(on_stack)
        .expect("702.183a: choosing the first mode records its tiered cost as paid");
    assert_eq!(
        additional.paid,
        vec![(terms::KeywordId("702.183a/tiered"), 0)]
    );
    assert_eq!(additional.mana, cost![]);
    game.play([
        TestPlayerActions::of(p1).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    assert!(game.moved(bears).to(GRAVEYARD).of(p2));
    assert_eq!(game.mana_pool(p1), mana![]);
    assert!(game.moved(thunder_magic).to(GRAVEYARD).of(p1));
    Ok(())
}

#[test]
fn thunder_magic_with_the_expensive_mode_pays_that_modes_cost_and_deals_eight_damage() -> TestResult
{
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([THUNDER_MAGIC]).mana_pool(mana![5, R, R]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [thunder_magic] = game.player(p1).cards_in(HAND).exactly::<1>(THUNDER_MAGIC)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(thunder_magic).choose_modes(&[2])])?;
    let [on_stack] = game.stack().exactly::<1>(THUNDER_MAGIC)?;
    let additional = game
        .get::<stack::CastWithAdditionalCosts>(on_stack)
        .expect("702.183a: choosing the third mode records its tiered cost as paid");
    assert_eq!(
        additional.paid,
        vec![(terms::KeywordId("702.183a/tiered"), 0)]
    );
    assert_eq!(additional.mana, cost![5, R]);
    game.play([
        TestPlayerActions::of(p1).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    assert!(game.moved(bears).to(GRAVEYARD).of(p2));
    assert_eq!(game.mana_pool(p1), mana![]);
    assert!(game.moved(thunder_magic).to(GRAVEYARD).of(p1));
    Ok(())
}

#[test]
fn thunder_magic_without_mana_for_the_chosen_mode_returns_the_cast() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([THUNDER_MAGIC]).mana_pool(mana![R]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [thunder_magic] = game.player(p1).cards_in(HAND).exactly::<1>(THUNDER_MAGIC)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let err = game.play([p1.cast(thunder_magic).choose_modes(&[1]).targeting(bears)]).unwrap_err();
    let [back] = game.player(p1).cards_in(HAND).exactly::<1>(THUNDER_MAGIC)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotPay { spell: back.into() }),
        "601.2h/732.1: a cast whose tiered cost cannot be paid is returned whole"
    );
    assert!(game.card(back).is_in(HAND).of(p1));
    assert_eq!(game.mana_pool(p1), mana![R]);
    assert!(game.card(bears).is_in(BATTLEFIELD).of(p2));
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
fn thunder_magic_with_two_modes_chosen_is_refused() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([THUNDER_MAGIC]).mana_pool(mana![R]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [thunder_magic] = game.player(p1).cards_in(HAND).exactly::<1>(THUNDER_MAGIC)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let err = game.play([p1.cast(thunder_magic).choose_modes(&[0, 1])]).unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::InvalidChoice {
            player: p1.id,
            why: actions::ChoiceWhy::TooMany { max: 1 }
        }),
        "702.183a: tiered means choose one, so two modes is refused"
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
