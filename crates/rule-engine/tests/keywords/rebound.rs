use crate::mana;
use crate::testing::*;
use crate::turns;
use crate::{EXILE, HAND};

#[test]
fn faithless_salvaging_cast_on_its_controllers_turn_is_offered_at_that_players_next_upkeep_not_the_opponents()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([FAITHLESS_SALVAGING, GRIZZLY_BEARS]).mana_pool(mana![1, R]),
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
