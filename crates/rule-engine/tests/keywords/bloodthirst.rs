use crate::counters;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, HAND, PLUS_ONE_PLUS_ONE};

#[test]
fn bloodthirst_enters_with_counters_only_after_damage_to_an_opponent() -> TestResult {
    for damage_first in [true, false] {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GOREHORN_MINOTAURS, LIGHTNING_BOLT]).mana_pool(mana![2, R, R, R]),
            P2,
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [minotaurs] = game.player(p1).cards_in(HAND).exactly::<1>(GOREHORN_MINOTAURS)?;
        if damage_first {
            game.play([
                p1.cast(bolt).targeting(p2).pass_priority(),
                p2.pass_priority(),
                p1.cast(minotaurs).pass_priority(),
                p2.pass_priority(),
            ])?;
        } else {
            game.play([p1.cast(minotaurs).pass_priority(), p2.pass_priority()])?;
        }
        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GOREHORN_MINOTAURS)?;
        let mut expected = counters::Counters::default();
        if damage_first {
            expected.add(PLUS_ONE_PLUS_ONE, 2);
            assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
        } else {
            assert_eq!(game.get::<counters::Counters>(entered), None);
        }
    }
    Ok(())
}
