use crate::counters;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD, HAND, PLUS_ONE_PLUS_ONE};

#[test]
fn sunburst_creature_enters_with_a_plus_one_plus_one_counter_per_color_spent() -> TestResult {
    for (pool, expected) in [(mana![5], 0), (mana![W, U, 3], 2), (mana![W, U, B, 2], 3)] {
        let (mut game, [p1, p2]) = MockGame::new([P1.hand([SKYREACH_MANTA]).mana_pool(pool), P2]);
        let [manta] = game.player(p1).cards_in(HAND).exactly::<1>(SKYREACH_MANTA)?;
        game.play([p1.cast(manta).pass_priority(), p2.pass_priority()])?;

        if expected == 0 {
            game.player(p1).cards_in(BATTLEFIELD).exactly::<0>(SKYREACH_MANTA)?;
            assert!(
                game.player(p1).cards_in(GRAVEYARD).has(SKYREACH_MANTA),
                "702.44b: no colored mana spent, so the 0/0 enters with no counters and dies"
            );
        } else {
            let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKYREACH_MANTA)?;
            let mut wanted = counters::Counters::default();
            wanted.add(PLUS_ONE_PLUS_ONE, expected);
            assert_eq!(
                game.get::<counters::Counters>(entered),
                Some(wanted),
                "702.44a: a +1/+1 counter for each color of mana spent to cast it"
            );
        }
    }
    Ok(())
}

#[test]
fn sunburst_noncreature_enters_with_charge_counters_per_color_spent() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([CLEARWATER_GOBLET]).mana_pool(mana![W, U, 3]), P2]);
    let [goblet] = game.player(p1).cards_in(HAND).exactly::<1>(CLEARWATER_GOBLET)?;
    game.play([p1.cast(goblet).pass_priority(), p2.pass_priority()])?;

    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CLEARWATER_GOBLET)?;
    let mut wanted = counters::Counters::default();
    wanted.add(magic_vocabulary::CHARGE, 2);
    assert_eq!(
        game.get::<counters::Counters>(entered),
        Some(wanted),
        "702.44a: otherwise, a charge counter for each color of mana spent to cast it"
    );
    Ok(())
}

#[test]
fn sunburst_entering_without_being_cast_gets_no_counters() -> TestResult {
    let (game, [p1, _p2]) = MockGame::new([P1.battlefield([CLEARWATER_GOBLET]), P2]);
    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CLEARWATER_GOBLET)?;
    assert!(
        game.get::<counters::Counters>(entered).is_none(),
        "702.44b: sunburst adds counters only from the stack as a resolving spell"
    );
    Ok(())
}
