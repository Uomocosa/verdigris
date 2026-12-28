use crate::MAY;
use crate::actions;
use crate::mana;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, EXILE, GRAVEYARD, HAND, LIBRARY};

#[test]
fn a_miracle_cast_temporal_mastery_exiles_itself_as_it_resolves() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
        P1.library([TEMPORAL_MASTERY, GRIZZLY_BEARS, LIGHTNING_BOLT]).battlefield([ISLAND, ISLAND]),
        P2,
    ]);
    let [mastery] = game.player(p1).cards_in(LIBRARY).exactly::<1>(TEMPORAL_MASTERY)?;
    let [island_1, island_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISLAND)?;

    game.play([p1.pass_priority(), p2.pass_priority(), p1.pass_priority()])?;
    game.play([p1.accept()])?;
    let mut idle_ticks = 0;
    while idle_ticks < 100
        && !matches!(game.pending_choice(), Some(actions::Choice::Pick(pick)) if pick.id == MAY && pick.player == p1.id)
    {
        if game.priority().holder.is_some() {
            game.pass_priority()?;
        } else {
            game.tick();
        }
        idle_ticks += 1;
    }
    game.play([p1.accept()])?;
    game.play([
        p1.activate_ability(island_1.ability()),
        p1.activate_ability(island_2.ability()),
    ])?;
    let mut idle_ticks = 0;
    while idle_ticks < 100 && game.stack().count() > 0 {
        if game.priority().holder.is_some() {
            game.pass_priority()?;
        } else {
            game.tick();
            idle_ticks += 1;
        }
    }
    assert!(
        game.moved(mastery).to(EXILE).of(p1),
        "Temporal Mastery: “Exile Temporal Mastery” (its own text, not 608.2n)"
    );
    assert!(!game.moved(mastery).to(GRAVEYARD).of(p1));
    Ok(())
}

#[test]
fn declining_the_reveal_puts_nothing_on_the_stack() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
        P1.library([TEMPORAL_MASTERY, GRIZZLY_BEARS]).battlefield([ISLAND, ISLAND]),
        P2,
    ]);
    let [mastery] = game.player(p1).cards_in(LIBRARY).exactly::<1>(TEMPORAL_MASTERY)?;
    let [island_1, island_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISLAND)?;

    game.play([p1.pass_priority(), p2.pass_priority(), p1.pass_priority()])?;
    assert!(
        matches!(game.pending_choice(), Some(actions::Choice::Pick(pick)) if pick.id == MAY && pick.player == p1.id),
        "702.94a: the reveal is offered"
    );
    game.play([p1.decline()])?;
    game.tick();

    assert_eq!(game.stack().count(), 0, "declined: no trigger on the stack");
    assert!(game.pending_choice().is_none());
    assert!(
        game.moved(mastery).to(HAND).of(p1),
        "the card stays in hand"
    );
    assert!(
        !game.is_tapped(island_1) && !game.is_tapped(island_2),
        "nothing was paid"
    );
    Ok(())
}

#[test]
fn revealing_but_declining_the_cast_keeps_the_card_in_hand() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
        P1.library([TEMPORAL_MASTERY, GRIZZLY_BEARS]).battlefield([ISLAND, ISLAND]),
        P2,
    ]);
    let [mastery] = game.player(p1).cards_in(LIBRARY).exactly::<1>(TEMPORAL_MASTERY)?;
    let [island_1, island_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISLAND)?;

    game.play([p1.pass_priority(), p2.pass_priority(), p1.pass_priority()])?;
    game.play([p1.accept()])?;
    let mut idle_ticks = 0;
    while idle_ticks < 100
        && !matches!(game.pending_choice(), Some(actions::Choice::Pick(pick)) if pick.id == MAY && pick.player == p1.id)
    {
        if game.priority().holder.is_some() {
            game.pass_priority()?;
        } else {
            game.tick();
        }
        idle_ticks += 1;
    }
    game.play([p1.decline()])?;
    game.tick();

    assert_eq!(game.stack().count(), 0);
    assert!(
        game.moved(mastery).to(HAND).of(p1),
        "702.94a: not cast, still in hand"
    );
    assert!(
        !game.is_tapped(island_1) && !game.is_tapped(island_2),
        "nothing was paid"
    );
    Ok(())
}

#[test]
fn the_second_card_of_a_two_card_draw_is_not_offered() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([DIVINATION])
            .library([GRIZZLY_BEARS, TEMPORAL_MASTERY, LIGHTNING_BOLT])
            .mana_pool(mana![2, U]),
        P2,
    ]);
    let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
    let [mastery] = game.player(p1).cards_in(LIBRARY).exactly::<1>(TEMPORAL_MASTERY)?;
    let _ = mastery;

    game.play([p1.cast(divination).pass_priority(), p2.pass_priority()])?;
    let mut idle_ticks = 0;
    while idle_ticks < 100 && !game.moved(mastery).to(HAND).of(p1) {
        game.tick();
        idle_ticks += 1;
    }
    let mut idle_ticks = 0;
    while idle_ticks < 100 && (game.stack().count() > 0 || game.pending_choice().is_some()) {
        if game.pending_choice().is_some() {
            game.tick();
            idle_ticks = 0;
            continue;
        }
        if game.priority().holder.is_some() {
            game.pass_priority()?;
            idle_ticks = 0;
        } else {
            game.tick();
            idle_ticks += 1;
        }
    }

    assert!(game.moved(mastery).to(HAND).of(p1), "both cards were drawn");
    assert_eq!(
        game.stack().count(),
        0,
        "702.94a: no offer for the second card"
    );
    assert!(game.pending_choice().is_none());
    Ok(())
}

#[test]
fn the_reveal_is_asked_before_the_second_card_of_one_instruction_is_drawn() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([DIVINATION])
            .library([TEMPORAL_MASTERY, GRIZZLY_BEARS, LIGHTNING_BOLT])
            .mana_pool(mana![2, U]),
        P2,
    ]);
    let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
    let [mastery] = game.player(p1).cards_in(LIBRARY).exactly::<1>(TEMPORAL_MASTERY)?;
    let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([p1.cast(divination).pass_priority(), p2.pass_priority()])?;
    assert!(
        matches!(game.pending_choice(), Some(actions::Choice::Pick(pick)) if pick.id == MAY && pick.player == p1.id),
        "702.94a: the reveal is asked mid-instruction"
    );
    assert!(
        game.moved(mastery).to(HAND).of(p1),
        "the first card was drawn"
    );
    assert!(
        game.card(bears).is_in(LIBRARY).of(p1),
        "121.2: the second card waits until the reveal is answered"
    );

    game.play([p1.accept()])?;
    let mut idle_ticks = 0;
    while idle_ticks < 100 && !game.moved(bears).to(HAND).of(p1) {
        game.tick();
        idle_ticks += 1;
    }
    assert!(
        game.moved(bears).to(HAND).of(p1),
        "then the second card is drawn"
    );
    let mut idle_ticks = 0;
    while idle_ticks < 100
        && !matches!(game.pending_choice(), Some(actions::Choice::Pick(pick)) if pick.id == MAY && pick.player == p1.id)
    {
        if game.priority().holder.is_some() {
            game.pass_priority()?;
        } else {
            game.tick();
        }
        idle_ticks += 1;
    }
    assert!(
        matches!(game.pending_choice(), Some(actions::Choice::Pick(pick)) if pick.id == MAY && pick.player == p1.id),
        "702.94a/608.2g: the cast is asked when the trigger resolves"
    );
    game.play([p1.decline()])?;
    game.tick();
    assert_eq!(game.stack().count(), 0);
    Ok(())
}

#[test]
fn the_first_card_of_an_opponents_turn_draw_is_offered_to_that_player() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1,
        P2.active()
            .hand([DIVINATION])
            .library([TEMPORAL_MASTERY, GRIZZLY_BEARS])
            .mana_pool(mana![2, U]),
    ]);
    let [divination] = game.player(p2).cards_in(HAND).exactly::<1>(DIVINATION)?;
    let [mastery] = game.player(p2).cards_in(LIBRARY).exactly::<1>(TEMPORAL_MASTERY)?;
    let _ = mastery;

    game.play([p2.cast(divination).pass_priority(), p1.pass_priority()])?;
    assert!(
        matches!(game.pending_choice(), Some(actions::Choice::Pick(pick)) if pick.id == MAY && pick.player == p2.id),
        "702.94a: first card drawn this turn, whoever’s turn it is"
    );
    game.play([p2.decline()])?;
    let mut idle_ticks = 0;
    while idle_ticks < 100 && (game.stack().count() > 0 || game.pending_choice().is_some()) {
        if game.pending_choice().is_some() {
            game.tick();
            idle_ticks = 0;
            continue;
        }
        if game.priority().holder.is_some() {
            game.pass_priority()?;
            idle_ticks = 0;
        } else {
            game.tick();
            idle_ticks += 1;
        }
    }
    assert_eq!(game.stack().count(), 0);
    Ok(())
}
