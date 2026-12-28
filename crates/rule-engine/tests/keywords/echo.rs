#[cfg(test)]
use crate::BATTLEFIELD;
use crate::GRAVEYARD;
use crate::HAND;
use crate::cards;
use crate::events;
use crate::mana;
use crate::testing::*;
use crate::turns;

#[test]
fn echo_triggers_only_in_the_first_upkeep_after_it_came_under_control() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([POUNCING_JAGUAR]).mana_pool(mana![G]).battlefield([FOREST]),
        P2,
    ]);
    let [jaguar] = game.player(p1).cards_in(HAND).exactly::<1>(POUNCING_JAGUAR)?;
    let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;

    game.play([p1.cast(jaguar).pass_priority(), p2.pass_priority()])?;
    let [jaguar] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(POUNCING_JAGUAR)?;

    game.play([p1.end_turn(), p2.end_turn()])?;
    game.play([p2.end_turn(), p1.end_turn()])?;
    game.play([p1.pass_to(turns::Step::Upkeep)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.pending_choice().is_some(),
        "702.30a: echo triggers at P1's first upkeep after the Jaguar came under P1's control"
    );
    game.play([p1.accept()])?;
    game.play([p1.activate_ability(forest.ability())])?;
    assert!(
        game.card(jaguar).is_in(BATTLEFIELD).of(p1),
        "118.12a: the echo cost was paid, so the Jaguar is not sacrificed"
    );

    game.play([p1.end_turn(), p2.end_turn()])?;
    game.play([p2.end_turn(), p1.end_turn()])?;
    game.play([p1.pass_to(turns::Step::Upkeep)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.pending_choice().is_none(),
        "702.30a: no echo at a later upkeep; it came under control before the last one"
    );
    assert_eq!(game.trigger_sources().len(), 0);
    assert!(game.card(jaguar).is_in(BATTLEFIELD).of(p1));
    Ok(())
}

#[test]
fn echo_sacrifices_when_its_controller_cannot_pay() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([POUNCING_JAGUAR]).mana_pool(mana![G]), P2]);
    let [jaguar] = game.player(p1).cards_in(HAND).exactly::<1>(POUNCING_JAGUAR)?;
    game.play([p1.cast(jaguar).pass_priority(), p2.pass_priority()])?;
    let [jaguar] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(POUNCING_JAGUAR)?;

    game.play([p1.end_turn(), p2.end_turn()])?;
    game.play([p2.end_turn(), p1.end_turn()])?;
    game.play([p1.pass_to(turns::Step::Upkeep)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.pending_choice().is_none(),
        "608.2d: nothing can pay the echo cost, so no question is asked"
    );
    assert!(game.moved(jaguar).to(GRAVEYARD).of(p1));
    Ok(())
}

#[test]
fn echo_triggers_again_after_control_returns() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([ACT_OF_TREASON]).mana_pool(mana![2, R]),
        P2.battlefield([POUNCING_JAGUAR, FOREST]),
    ]);
    let [act] = game.player(p1).cards_in(HAND).exactly::<1>(ACT_OF_TREASON)?;
    let [jaguar] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(POUNCING_JAGUAR)?;
    let [forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;

    game.play([
        p1.cast(act).targeting(jaguar).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    game.tick();
    assert_eq!(
        game.get::<cards::Controller>(jaguar),
        Some(cards::Controller(p1.id)),
        "613.1b: Act of Treason gives P1 control until end of turn"
    );

    game.play([p1.end_turn(), p2.end_turn()])?;
    assert!(
        game.did_rows::<events::GainControl>().iter().any(|row| {
            row.arg == *events::GainControl::PLAYER
                && row.value == frogmyr::Value::Entity((*p2.id).to_bits())
        }),
        "514.2/613.1b: control returned to P2 at cleanup"
    );

    game.play([p2.pass_to(turns::Step::Upkeep)])?;
    game.tick();
    game.tick();
    assert_eq!(
        game.trigger_sources(),
        vec![*jaguar],
        "702.30a: echo is on the stack at P2's upkeep"
    );
    game.play([p2.pass_priority(), p1.pass_priority()])?;
    assert!(
        game.pending_choice().is_some(),
        "608.2d/118.12a: P2 may pay the echo cost when it resolves"
    );
    game.play([p2.accept()])?;
    game.play([p2.activate_ability(forest.ability())])?;
    assert!(game.card(jaguar).is_in(BATTLEFIELD).of(p2));
    Ok(())
}
