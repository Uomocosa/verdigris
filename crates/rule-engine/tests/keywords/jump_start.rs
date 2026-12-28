use crate::HAND;
use crate::cards;
use crate::mana;
use crate::stack;
use crate::testing::*;
use crate::{EXILE, GRAVEYARD};
use vocabulary::terms;

#[test]
fn casting_radical_idea_with_jump_start_discards_a_card_draws_and_exiles_it() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([FOREST]).graveyard([RADICAL_IDEA]).mana_pool(mana![1, U]),
        P2,
    ]);
    let [radical_idea] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RADICAL_IDEA)?;
    let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
    game.play([p1.cast(radical_idea).accept()])?;
    game.play([p1.discard([forest])])?;
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    assert!(game.moved(forest).to(GRAVEYARD).of(p1));
    let [on_stack] = game.stack().exactly::<1>(RADICAL_IDEA)?;
    assert!(
        game.app.world().get::<stack::CastWithAlternativeCost>(*on_stack).is_none(),
        "702.133a: jump-start is an additional cost, not an alternative cost"
    );
    let additional = game
        .app
        .world()
        .get::<stack::CastWithAdditionalCosts>(*on_stack)
        .cloned()
        .expect("jump-start cast should be marked with its additional cost");
    assert!(
        additional.paid.contains(&(terms::KeywordId("702.133a/jump-start"), 0)),
        "702.133a: the jump-start additional cost was paid"
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [_drawn] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    assert!(game.moved(radical_idea).to(EXILE).of(p1));
    assert!(!game.card(radical_idea).is_in(GRAVEYARD).of(p1));
    Ok(())
}

#[test]
fn casting_radical_idea_from_hand_puts_it_into_graveyard() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([RADICAL_IDEA]).mana_pool(mana![1, U]), P2]);
    let [radical_idea] = game.player(p1).cards_in(HAND).exactly::<1>(RADICAL_IDEA)?;
    game.play([
        p1.cast(radical_idea),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    let [_drawn] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    assert!(game.moved(radical_idea).to(GRAVEYARD).of(p1));
    assert!(!game.card(radical_idea).is_in(EXILE).of(p1));
    Ok(())
}
