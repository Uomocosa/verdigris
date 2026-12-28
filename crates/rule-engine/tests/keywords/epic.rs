use crate::actions;
use crate::mana;
use crate::stack;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, EXILE, GRAVEYARD, HAND};

#[test]
fn an_epic_spell_is_copied_at_each_upkeep_and_its_copies_do_not_copy_again() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([ENDLESS_SWARM, GRIZZLY_BEARS, GRIZZLY_BEARS]).mana_pool(mana![5, G, G, G]),
        P2,
    ]);
    let [swarm] = game.player(p1).cards_in(HAND).exactly::<1>(ENDLESS_SWARM)?;
    game.play([p1.cast(swarm).pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(SNAKE_TOKEN)?;
    assert_eq!(
        game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
        1
    );

    for _ in 0..200 {
        let turn = *game.turn();
        if turn.number == 3 && turn.step == turns::Step::Upkeep && turn.active == p1.id {
            break;
        }
        game.pass_priority_all()?;
    }
    for _ in 0..8 {
        game.pass_priority_all()?;
    }
    game.player(p1).cards_in(BATTLEFIELD).exactly::<4>(SNAKE_TOKEN)?;
    assert_eq!(
        game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
        1,
        "702.50a: the copy has no epic ability"
    );

    for _ in 0..200 {
        let turn = *game.turn();
        if turn.number == 5 && turn.step == turns::Step::Upkeep && turn.active == p1.id {
            break;
        }
        game.pass_priority_all()?;
    }
    for _ in 0..8 {
        game.pass_priority_all()?;
    }
    game.player(p1).cards_in(BATTLEFIELD).exactly::<7>(SNAKE_TOKEN)?;
    assert_eq!(
        game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
        1,
        "702.50a: still the one delayed trigger"
    );
    Ok(())
}

#[test]
fn a_resolved_epic_spell_prevents_its_controller_from_casting_spells() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([ENDLESS_SWARM, LIGHTNING_BOLT, GRIZZLY_BEARS]).mana_pool(mana![5, G, G, G, R]),
        P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
    ]);
    let [swarm] = game.player(p1).cards_in(HAND).exactly::<1>(ENDLESS_SWARM)?;
    let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    game.play([p1.cast(swarm).pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(SNAKE_TOKEN)?;
    assert_eq!(
        game.with_query::<&crate::stack::DelayedTrigger, _>(|found| found.iter().count()),
        1,
        "702.50a: the delayed triggered ability"
    );

    game.act(p1, actions::Action::cast(bolt.into()))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotCast { spell: bolt.into() }),
        "702.50a: “For the rest of the game, you can’t cast spells”"
    );
    assert!(game.card(bolt).is_in(HAND).of(p1));
    game.assert_legal_actions_agree()?;
    Ok(())
}

#[test]
#[ignore = "known bug: a rebound cast from exile is still offered at the upkeep after the controller's epic spell resolved; expected: 702.50b (\"A player can’t cast spells once a spell with epic they control resolves\"), 702.88a (rebound's cast at the upkeep); fix: the cast-during-resolution path asks the same legality check as 601.2a"]
fn a_rebound_spell_is_not_cast_at_upkeep_once_epic_locks_its_controller() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([FAITHLESS_SALVAGING, ENDLESS_SWARM, GRIZZLY_BEARS])
            .mana_pool(mana![5, G, G, G, 1, R]),
        P2,
    ]);
    let [salvaging] = game.player(p1).cards_in(HAND).exactly::<1>(FAITHLESS_SALVAGING)?;
    let [swarm] = game.player(p1).cards_in(HAND).exactly::<1>(ENDLESS_SWARM)?;
    let [discarded] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(salvaging).pass_priority(), p2.pass_priority()])?;
    for _ in 0..10 {
        if game.pending_choice().is_some() {
            break;
        }
        game.tick();
    }
    game.play([p1.discard([discarded])])?;
    game.tick();
    game.tick();
    let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(FAITHLESS_SALVAGING)?;
    game.play([p1.cast(swarm).pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ENDLESS_SWARM)?;
    for _ in 0..40 {
        if game.pending_choice().is_some() {
            break;
        }
        game.pass_priority_all()?;
    }
    if let Some(actions::Choice::Pick(choice)) = game.pending_choice() {
        let triggers: Vec<bevy::prelude::Entity> =
            choice.fixed().unwrap().iter().copied().collect();
        game.play([p1.order_triggers([triggers[0], triggers[1]])])?;
    }
    for _ in 0..40 {
        if game.pending_choice().is_some() {
            break;
        }
        game.pass_priority_all()?;
    }
    game.play([p1.accept()])?;
    assert!(
        !game.stack().has(FAITHLESS_SALVAGING),
        "702.50b: the epic-locked controller casts nothing, the rebound cast of {exiled:?} included"
    );
    Ok(())
}

#[test]
fn a_countered_epic_spell_neither_locks_nor_copies_its_controller() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([ENDLESS_SWARM, LIGHTNING_BOLT]).mana_pool(mana![3, G, G, G, R, R, R]),
        P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
    ]);
    let [swarm] = game.player(p1).cards_in(HAND).exactly::<1>(ENDLESS_SWARM)?;
    let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;
    game.play([p1.cast(swarm).pass_priority()])?;
    let [swarm_on_stack] = game.stack().exactly::<1>(ENDLESS_SWARM)?;
    game.play([
        p2.cast(cancel).targeting(swarm_on_stack).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert_eq!(
        game.with_query::<&crate::stack::DelayedTrigger, _>(|found| found.iter().count()),
        0,
        "702.50b: a countered spell never resolved"
    );
    game.play([
        p1.cast(bolt).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(
        game.life(p2),
        17,
        "the epic controller can still cast spells"
    );
    Ok(())
}
