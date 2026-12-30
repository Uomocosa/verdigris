use crate::counters;
use crate::events;
use crate::mana;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, GRAVEYARD, HAND};

#[test]
fn vanishing_keyword_enters_with_time_counters() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([WANING_WURM]).mana_pool(mana![3, B]), P2]);
    let [waning_wurm] = game.player(p1).cards_in(HAND).exactly::<1>(WANING_WURM)?;
    game.play([p1.cast(waning_wurm).pass_priority(), p2.pass_priority()])?;

    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WANING_WURM)?;
    let mut time = counters::Counters::default();
    time.add(magic_vocabulary::TIME, 2);
    assert_eq!(game.get::<counters::Counters>(entered), Some(time));
    assert!(
        game.did_rows::<events::PutCounters>().is_empty(),
        "614.1c/122.6: the counters arrive with the move, not as a later PutCounters event"
    );
    Ok(())
}

#[test]
fn vanishing_removes_a_time_counter_each_upkeep_and_sacrifices_on_the_last() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([WANING_WURM]).mana_pool(mana![3, B]), P2]);
    let [wurm] = game.player(p1).cards_in(HAND).exactly::<1>(WANING_WURM)?;
    game.play([p1.cast(wurm).pass_priority(), p2.pass_priority()])?;
    let [wurm] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WANING_WURM)?;
    let time_counters = |game: &MockGame| {
        game.get::<counters::Counters>(wurm).map_or(0, |held| held.get(magic_vocabulary::TIME))
    };
    assert_eq!(time_counters(&game), 2);

    game.play([p1.end_turn(), p2.end_turn()])?;
    game.play([p2.end_turn(), p1.end_turn()])?;
    game.play([p1.pass_to(turns::Step::Upkeep)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(time_counters(&game), 1);

    game.play([p1.end_turn(), p2.end_turn()])?;
    game.play([p2.end_turn(), p1.end_turn()])?;
    game.play([p1.pass_to(turns::Step::Upkeep)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(time_counters(&game), 0);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(game.moved(wurm).to(GRAVEYARD).of(p1));
    Ok(())
}
