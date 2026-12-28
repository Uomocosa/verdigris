use crate::counters;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD, HAND, PLUS_ONE_PLUS_ONE};

#[test]
fn graft_moves_a_counter_onto_an_entering_creature() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([SIMIC_INITIATE, GRIZZLY_BEARS]).mana_pool(mana![1, G, G]),
        P2,
    ]);
    let [initiate_card] = game.player(p1).cards_in(HAND).exactly::<1>(SIMIC_INITIATE)?;
    let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(initiate_card).pass_priority(), p2.pass_priority()])?;
    let [initiate] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SIMIC_INITIATE)?;
    let mut one_counter = counters::Counters::default();
    one_counter.add(PLUS_ONE_PLUS_ONE, 1);
    assert_eq!(
        game.get::<counters::Counters>(initiate),
        Some(one_counter.clone())
    );

    game.play([p1.cast(bears).pass_priority(), p2.pass_priority()])?;
    assert_eq!(game.stack().count(), 1);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.accept()])?;
    game.pass_priority()?;

    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    assert_eq!(game.get::<counters::Counters>(entered), Some(one_counter));
    assert!(
        game.get::<counters::Counters>(initiate)
            .is_none_or(|held| held.get(PLUS_ONE_PLUS_ONE) == 0)
    );
    assert!(game.player(p1).cards_in(GRAVEYARD).has(SIMIC_INITIATE));

    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([SIMIC_INITIATE, GRIZZLY_BEARS]).mana_pool(mana![1, G, G]),
        P2,
    ]);
    let [initiate_card] = game.player(p1).cards_in(HAND).exactly::<1>(SIMIC_INITIATE)?;
    let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.cast(initiate_card).pass_priority(), p2.pass_priority()])?;
    let [initiate] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SIMIC_INITIATE)?;
    game.play([p1.cast(bears).pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.decline()])?;

    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    assert!(
        game.get::<counters::Counters>(entered).is_none_or(|held| held.get(PLUS_ONE_PLUS_ONE) == 0)
    );
    assert_eq!(
        game.get::<counters::Counters>(initiate).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
        Some(1)
    );
    assert!(game.card(initiate).is_in(BATTLEFIELD).of(p1));
    Ok(())
}
