use crate::HAND;
use crate::mana;
use crate::stack;
use crate::testing::*;
use bevy::prelude::Entity;

#[test]
fn replicate_copies_train_of_thought_for_each_payment() -> TestResult {
    let (mut game, [p1, _p2]) =
        MockGame::new([P1.hand([TRAIN_OF_THOUGHT]).mana_pool(mana![3, U, U, U]), P2]);
    let [train] = game.player(p1).cards_in(HAND).exactly::<1>(TRAIN_OF_THOUGHT)?;
    game.play([p1.cast(train).accept()])?;
    game.play([p1.accept()])?;
    game.play([p1.decline()])?;
    assert_eq!(game.mana_pool(p1), mana![]);
    game.pass_priority_all()?;
    let [a, b, c] = game.stack().exactly::<3>(TRAIN_OF_THOUGHT)?;
    let copies: Vec<Entity> = [a, b, c]
        .into_iter()
        .map(|card| *card)
        .filter(|entity| game.has::<stack::SpellCopy>(*entity))
        .collect();
    assert_eq!(copies.len(), 2, "707.10: two copies for two payments");
    for copy in copies {
        assert_eq!(
            game.get::<stack::CastWithAdditionalCosts>(copy)
                .map(|marker| marker
                    .times_paid(vocabulary::terms::KeywordId("702.56a/replicate"), 0)),
            Some(2),
            "707.10: the copy carries the additional costs paid for the original"
        );
        assert!(
            game.get::<stack::CastWithAdditionalCosts>(copy)
                .is_some_and(|marker| marker.pending.is_empty()),
            "707.10: a copy is not cast, so no cost is pending on it"
        );
    }
    for _ in 0..4 {
        game.pass_priority_all()?;
    }
    assert_eq!(game.player(p1).cards_in(HAND).count(), 3);
    Ok(())
}

#[test]
fn multiple_instances_of_replicate_each_pay_separately() -> TestResult {
    let (mut game, [p1, _p2]) =
        MockGame::new([P1.hand([GARY_REPLICATOR]).mana_pool(mana![3, U, U]), P2]);
    let [gary] = game.player(p1).cards_in(HAND).exactly::<1>(GARY_REPLICATOR)?;
    game.play([p1.cast(gary).decline()])?;
    game.play([p1.accept()])?;
    game.play([p1.decline()])?;
    assert_eq!(game.mana_pool(p1), mana![]);
    game.pass_priority_all()?;
    let [a, b] = game.stack().exactly::<2>(GARY_REPLICATOR)?;
    let copies: Vec<Entity> = [a, b]
        .into_iter()
        .map(|card| *card)
        .filter(|entity| game.has::<stack::SpellCopy>(*entity))
        .collect();
    assert_eq!(
        copies.len(),
        1,
        "702.56b: one copy for the one instance paid"
    );
    assert_eq!(
        game.get::<stack::CastWithAdditionalCosts>(copies[0])
            .map(|marker| marker.times_paid(vocabulary::terms::KeywordId("702.56a/replicate"), 1)),
        Some(1),
        "702.56b: the copy carries the second instance's payment"
    );
    assert_eq!(
        game.get::<stack::CastWithAdditionalCosts>(copies[0])
            .map(|marker| marker.times_paid(vocabulary::terms::KeywordId("702.56a/replicate"), 0)),
        Some(0),
        "702.56b: the first instance was not paid"
    );
    Ok(())
}

#[test]
fn train_of_thought_without_replicate_draws_one_and_does_not_trigger() -> TestResult {
    let (mut game, [p1, _p2]) =
        MockGame::new([P1.hand([TRAIN_OF_THOUGHT]).mana_pool(mana![1, U]), P2]);
    let [train] = game.player(p1).cards_in(HAND).exactly::<1>(TRAIN_OF_THOUGHT)?;
    game.play([p1.cast(train).decline()])?;
    assert_eq!(game.trigger_sources().len(), 0);
    game.pass_priority_all()?;
    assert_eq!(game.player(p1).cards_in(HAND).count(), 1);
    Ok(())
}

#[test]
fn replicate_copies_a_countered_train_of_thought() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([TRAIN_OF_THOUGHT]).mana_pool(mana![2, U, U]),
        P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
    ]);
    let [train] = game.player(p1).cards_in(HAND).exactly::<1>(TRAIN_OF_THOUGHT)?;
    let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;
    game.play([p1.cast(train).accept()])?;
    game.play([p1.decline()])?;
    game.play([p1.pass_priority()])?;
    let [train_on_stack] = game.stack().exactly::<1>(TRAIN_OF_THOUGHT)?;
    game.play([p2.cast(cancel).targeting(train_on_stack)])?;
    for _ in 0..4 {
        game.pass_priority_all()?;
    }
    assert_eq!(game.player(p1).cards_in(HAND).count(), 1);
    Ok(())
}

#[test]
fn replicate_copies_a_countered_pyromatics() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([PYROMATICS]).mana_pool(mana![2, R, R]),
        P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
    ]);
    let [pyromatics] = game.player(p1).cards_in(HAND).exactly::<1>(PYROMATICS)?;
    let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;
    game.play([p1.cast(pyromatics).accept()])?;
    game.play([p1.decline()])?;
    game.play([TestPlayerActions::of(p1).targeting(p2).pass_priority()])?;
    let [pyromatics_on_stack] = game.stack().exactly::<1>(PYROMATICS)?;
    game.play([
        p2.cast(cancel).targeting(pyromatics_on_stack).pass_priority(),
        p1.pass_priority(),
    ])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.decline()])?;
    game.pass_priority_all()?;
    assert_eq!(game.life(p2), 19);
    Ok(())
}
