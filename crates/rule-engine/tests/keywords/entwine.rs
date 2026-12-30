use crate::actions;
use crate::cost;
use crate::mana;
use crate::stack;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD, HAND};
use magic_vocabulary::terms;

#[test]
fn barbed_lightning_entwined_deals_damage_with_both_modes_for_the_entwine_cost() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([BARBED_LIGHTNING]).mana_pool(mana![2, R, 2]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [lightning] = game.player(p1).cards_in(HAND).exactly::<1>(BARBED_LIGHTNING)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.assert_legal_actions_agree()?;
    game.play([p1.cast(lightning).choose_modes(&[0, 1])])?;
    let [on_stack] = game.stack().exactly::<1>(BARBED_LIGHTNING)?;
    let additional = game
        .get::<stack::CastWithAdditionalCosts>(on_stack)
        .expect("702.42a: choosing all modes records the entwine cost as paid");
    assert_eq!(
        additional.paid,
        vec![(terms::KeywordId("702.42a/entwine"), 0)]
    );
    assert_eq!(additional.mana, cost![2]);
    game.play([
        TestPlayerActions::of(p1).targeting(bears).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    assert!(game.moved(bears).to(GRAVEYARD).of(p2));
    assert_eq!(game.life(p2), 17);
    assert_eq!(game.mana_pool(p1), mana![]);
    assert!(game.moved(lightning).to(GRAVEYARD).of(p1));
    Ok(())
}

#[test]
fn barbed_lightning_with_one_mode_costs_only_its_mana_cost() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([BARBED_LIGHTNING]).mana_pool(mana![2, R]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [lightning] = game.player(p1).cards_in(HAND).exactly::<1>(BARBED_LIGHTNING)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.cast(lightning).choose_modes(&[0]).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert!(game.moved(bears).to(GRAVEYARD).of(p2));
    assert_eq!(game.life(p2), 20);
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}

#[test]
fn barbed_lightning_entwined_without_mana_to_pay_returns_the_cast() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([BARBED_LIGHTNING]).mana_pool(mana![2, R]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [lightning] = game.player(p1).cards_in(HAND).exactly::<1>(BARBED_LIGHTNING)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(lightning)])?;
    let Some(actions::Choice::Modes(choice)) = game.pending_choice() else {
        panic!("702.42a: casting Barbed Lightning asks for its modes");
    };
    assert_eq!(
        choice.count,
        actions::Count { min: 1, max: 2 },
        "702.42a: all modes are offered whatever the pool holds, as kicker is"
    );
    let err = game
        .play([TestPlayerActions::of(p1).choose_modes(&[0, 1]).targeting(bears).targeting(p2)])
        .unwrap_err();
    let [back] = game.player(p1).cards_in(HAND).exactly::<1>(BARBED_LIGHTNING)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotPay { spell: back.into() }),
        "601.2h/732.1: an entwined cast that cannot be paid is returned whole"
    );
    assert!(game.card(back).is_in(HAND).of(p1));
    assert_eq!(game.mana_pool(p1), mana![2, R]);
    assert_eq!(game.life(p2), 20);
    game.play([
        p1.cast(back).choose_modes(&[1]).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(game.life(p2), 17);
    assert_eq!(game.pt(bears), Some(crate::pt!(2, 2)));
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}

#[test]
fn barbed_lightning_entwined_tapping_mountains_at_601_2g_pays_for_both_modes() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([MOUNTAIN, MOUNTAIN]).hand([BARBED_LIGHTNING]).mana_pool(mana![2, R]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [lightning] = game.player(p1).cards_in(HAND).exactly::<1>(BARBED_LIGHTNING)?;
    let [mountain_1, mountain_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(MOUNTAIN)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(lightning).choose_modes(&[0, 1])])?;
    game.play([TestPlayerActions::of(p1).targeting(bears).targeting(p2)])?;
    game.play([
        p1.activate_ability(mountain_1.ability()),
        p1.activate_ability(mountain_2.ability()),
    ])?;
    assert!(game.is_tapped(mountain_1));
    assert!(game.is_tapped(mountain_2));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    assert!(game.moved(bears).to(GRAVEYARD).of(p2));
    assert_eq!(game.life(p2), 17);
    assert_eq!(game.mana_pool(p1), mana![]);
    assert!(game.moved(lightning).to(GRAVEYARD).of(p1));
    Ok(())
}
