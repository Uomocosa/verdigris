use crate::HAND;
use crate::counters;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD, PLUS_ONE_PLUS_ONE};

#[test]
fn modular_transfers_last_known_counters_to_an_artifact_creature() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([ARCBOUND_WORKER, ARCBOUND_WORKER]).mana_pool(mana![1, 1]),
        P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
    ]);
    let [worker, worker_target] = game.player(p1).cards_in(HAND).exactly::<2>(ARCBOUND_WORKER)?;
    let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    let plus_one_counters = |game: &MockGame, card| {
        game.get::<counters::Counters>(card).map_or(0, |held| held.get(PLUS_ONE_PLUS_ONE))
    };

    game.play([p1.cast(worker).pass_priority(), p2.pass_priority()])?;
    let [worker] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ARCBOUND_WORKER)?;
    game.play([p1.cast(worker_target).pass_priority(), p2.pass_priority()])?;
    let [_, worker_target] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ARCBOUND_WORKER)?;
    assert_eq!(plus_one_counters(&game, worker), 1);
    assert_eq!(plus_one_counters(&game, worker_target), 1);

    game.play([
        p1.pass_priority(),
        p2.cast(bolt).targeting(worker).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(worker).to(GRAVEYARD).of(p1));
    assert!(game.target_choice().is_some());
    game.play([TestPlayerActions::of(p1).targeting(worker_target)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.accept()])?;
    assert_eq!(plus_one_counters(&game, worker_target), 2);
    Ok(())
}
