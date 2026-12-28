use crate::counters;
use crate::events;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, HAND};

#[test]
fn vanishing_keyword_enters_with_time_counters() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([WANING_WURM]).mana_pool(mana![3, B]), P2]);
    let [waning_wurm] = game.player(p1).cards_in(HAND).exactly::<1>(WANING_WURM)?;
    game.play([p1.cast(waning_wurm).pass_priority(), p2.pass_priority()])?;

    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WANING_WURM)?;
    let mut time = counters::Counters::default();
    time.add(vocabulary::TIME, 2);
    assert_eq!(game.get::<counters::Counters>(entered), Some(time));
    assert!(
        game.did_rows::<events::PutCounters>().is_empty(),
        "614.1c/122.6: the counters arrive with the move, not as a later PutCounters event"
    );
    Ok(())
}
