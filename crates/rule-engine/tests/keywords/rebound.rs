use crate::mana;
use crate::testing::*;
use crate::turns;
use crate::{EXILE, GRAVEYARD, HAND};

#[test]
fn faithless_salvaging_cast_on_its_controllers_turn_is_offered_at_that_players_next_upkeep_not_the_opponents()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([FAITHLESS_SALVAGING, GRIZZLY_BEARS, FOREST]).mana_pool(mana![1, R]),
        P2,
    ]);
    let [salvaging] = game.player(p1).cards_in(HAND).exactly::<1>(FAITHLESS_SALVAGING)?;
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
    assert!(
        game.moved(salvaging).to(EXILE).of(p1),
        "702.88a rebound exiles it"
    );

    for _ in 0..200 {
        let turn = *game.turn();
        if turn.step == turns::Step::Upkeep && turn.active == p2.id {
            break;
        }
        game.pass_priority_all()?;
    }
    game.pass_priority_all()?;
    assert!(
        game.pending_choice().is_none(),
        "702.88a: \"your next upkeep\" is P1's, so the opponent's upkeep does not offer the cast"
    );

    for _ in 0..200 {
        let turn = *game.turn();
        if turn.step == turns::Step::Upkeep && turn.active == p1.id {
            break;
        }
        game.pass_priority_all()?;
    }
    for _ in 0..40 {
        if game.pending_choice().is_some() {
            break;
        }
        game.pass_priority_all()?;
    }
    assert!(
        game.pending_choice().is_some(),
        "702.88a: the rebound trigger asks at the controller's upkeep"
    );
    Ok(())
}

#[test]
fn faithless_salvaging_cast_from_hand_exiles_and_declining_rebound_at_the_next_upkeep_leaves_it_exiled()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([FAITHLESS_SALVAGING, GRIZZLY_BEARS, FOREST]).mana_pool(mana![1, R]),
        P2,
    ]);
    let [salvaging] = game.player(p1).cards_in(HAND).exactly::<1>(FAITHLESS_SALVAGING)?;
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
    assert!(game.moved(discarded).to(GRAVEYARD).of(p1));
    assert!(
        game.moved(salvaging).to(EXILE).of(p1),
        "702.88a rebound exiles it"
    );
    assert!(!game.card(salvaging).is_in(GRAVEYARD).of(p1));
    let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(FAITHLESS_SALVAGING)?;
    assert_eq!(game.mana_pool(p1), mana![], "the {{1}}{{R}} salvaging cost");

    let err = game.play([p1.cast(exiled)]).unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&crate::actions::Rejected::CannotCast {
            spell: exiled.into()
        }),
        "702.88a: not castable until the next upkeep"
    );

    for _ in 0..40 {
        if game.pending_choice().is_some() {
            break;
        }
        game.pass_priority_all()?;
    }
    assert!(
        game.pending_choice().is_some(),
        "the rebound trigger asks at the upkeep"
    );
    game.play([p1.decline()])?;
    game.tick();
    game.tick();
    assert!(
        game.card(exiled).is_in(EXILE).of(p1),
        "declining leaves it in exile"
    );
    assert!(!game.stack().has(FAITHLESS_SALVAGING));

    for _ in 0..40 {
        let turn = *game.turn();
        if turn.number == 3 && turn.active == p1.id && turn.step == turns::Step::PrecombatMain {
            break;
        }
        game.pass_priority_all()?;
    }
    let err = game.play([p1.cast(exiled)]).unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&crate::actions::Rejected::CannotCast {
            spell: exiled.into()
        }),
        "702.88a: after declining, the trigger is gone and the card stays exiled"
    );
    assert!(game.card(exiled).is_in(EXILE).of(p1));
    Ok(())
}

#[test]
fn a_rebound_card_exiled_by_another_effect_cannot_be_cast_for_free_from_exile() -> TestResult {
    let (mut game, [p1, _p2]) =
        MockGame::new([P1.exile([FAITHLESS_SALVAGING]).mana_pool(mana![1, R]), P2]);
    let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(FAITHLESS_SALVAGING)?;
    let err = game.play([p1.cast(exiled)]).unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&crate::actions::Rejected::CannotCast {
            spell: exiled.into()
        })
    );
    assert!(game.card(exiled).is_in(EXILE).of(p1));
    assert_eq!(game.mana_pool(p1), mana![1, R]);
    Ok(())
}
