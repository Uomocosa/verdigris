use crate::BATTLEFIELD;
use crate::HAND;
use crate::actions;
use crate::cards;
use crate::mana;
use crate::testing::*;

#[test]
fn another_player_pays_part_of_the_generic_cost_with_assist() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([CHARGING_BINOX]).mana_pool(mana![6, G]),
        P2.battlefield([FOREST]),
    ]);
    let [binox] = game.player(p1).cards_in(HAND).exactly::<1>(CHARGING_BINOX)?;
    let [forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;

    game.play([p1.cast(binox)])?;
    game.act(p1, actions::Action::Choose(vec![*p2]))?;
    game.play([p2.activate_ability(forest.ability())])?;
    game.play([TestPlayerActions::of(p2).choose_number(1)])?;

    assert!(game.stack().has(CHARGING_BINOX), "the spell is cast");
    game.expect([
        P1.empty_hand().mana_pool(cards::ManaPool::EMPTY),
        P2.battlefield([FOREST]).mana_pool(cards::ManaPool::EMPTY),
    ])?;
    assert!(game.is_tapped(forest));
    Ok(())
}

#[test]
fn declining_an_assisting_player_casts_the_spell_at_full_price() -> TestResult {
    let (mut game, [p1, _p2]) =
        MockGame::new([P1.hand([CHARGING_BINOX]).mana_pool(mana![7, G]), P2]);
    let [binox] = game.player(p1).cards_in(HAND).exactly::<1>(CHARGING_BINOX)?;

    game.play([p1.cast(binox)])?;
    game.act(p1, actions::Action::Choose(vec![]))?;

    assert!(game.stack().has(CHARGING_BINOX), "the spell is cast");
    game.expect([P1.empty_hand().mana_pool(cards::ManaPool::EMPTY)])?;
    Ok(())
}
