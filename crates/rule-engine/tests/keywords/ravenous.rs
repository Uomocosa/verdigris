use crate::cards;
use crate::counters;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, HAND, PLUS_ONE_PLUS_ONE};

#[test]
fn ravenous_enters_with_x_counters_and_draws_a_card_at_five_or_more() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([JACKED_RABBIT]).mana_pool(mana![6, W]), P2]);
    let [rabbit] = game.player(p1).cards_in(HAND).exactly::<1>(JACKED_RABBIT)?;
    game.play([
        p1.cast(rabbit).choose_number(5).pass_priority(),
        p2.pass_priority(),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(JACKED_RABBIT)?;
    let mut wanted = counters::Counters::default();
    wanted.add(PLUS_ONE_PLUS_ONE, 5);
    assert_eq!(
        game.get::<counters::Counters>(entered),
        Some(wanted),
        "702.156a: ravenous enters with X +1/+1 counters on it"
    );
    assert_eq!(
        game.mana_pool(p1),
        cards::ManaPool::EMPTY,
        "601.2b: the announced X is paid as generic mana on top of the printed cost"
    );
    game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    Ok(())
}

#[test]
fn ravenous_below_five_enters_with_counters_but_draws_no_card() -> TestResult {
    for (pool, announced, expected) in [(mana![5, W], 4, 4), (mana![1, W], 0, 0)] {
        let (mut game, [p1, p2]) = MockGame::new([P1.hand([JACKED_RABBIT]).mana_pool(pool), P2]);
        let [rabbit] = game.player(p1).cards_in(HAND).exactly::<1>(JACKED_RABBIT)?;
        game.play([
            p1.cast(rabbit).choose_number(announced).pass_priority(),
            p2.pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(JACKED_RABBIT)?;
        if expected == 0 {
            assert!(
                game.get::<counters::Counters>(entered).is_none(),
                "702.156a: X announced as 0 enters with no counters"
            );
        } else {
            let mut wanted = counters::Counters::default();
            wanted.add(PLUS_ONE_PLUS_ONE, expected);
            assert_eq!(
                game.get::<counters::Counters>(entered),
                Some(wanted),
                "702.156a: ravenous enters with X +1/+1 counters on it"
            );
        }
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        game.player(p1).cards_in(HAND).exactly::<0>(GRIZZLY_BEARS)?;
    }
    Ok(())
}

#[test]
fn ravenous_without_being_cast_enters_with_no_counters_and_no_draw() -> TestResult {
    let (game, [p1, _p2]) = MockGame::new([P1.battlefield([JACKED_RABBIT]), P2]);
    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(JACKED_RABBIT)?;
    assert!(
        game.get::<counters::Counters>(entered).is_none(),
        "107.3m: unstated X for a permanent not cast is 0"
    );
    game.player(p1).cards_in(HAND).exactly::<0>(GRIZZLY_BEARS)?;
    Ok(())
}

#[test]
fn ravenous_x_funded_only_by_mana_abilities() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([LLANOWAR_ELVES, LLANOWAR_ELVES, LLANOWAR_ELVES])
            .hand([JACKED_RABBIT])
            .mana_pool(mana![W]),
        P2,
    ]);
    let [rabbit] = game.player(p1).cards_in(HAND).exactly::<1>(JACKED_RABBIT)?;
    let [elves_1, elves_2, elves_3] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(LLANOWAR_ELVES)?;
    game.play([
        p1.cast(rabbit)
            .choose_number(2)
            .activate_ability(elves_1.mana_ability(cards::ManaType::from(cards::Color::Green)))
            .activate_ability(elves_2.mana_ability(cards::ManaType::from(cards::Color::Green)))
            .activate_ability(elves_3.mana_ability(cards::ManaType::from(cards::Color::Green)))
            .pass_priority(),
        p2.pass_priority(),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(JACKED_RABBIT)?;
    let mut wanted = counters::Counters::default();
    wanted.add(PLUS_ONE_PLUS_ONE, 2);
    assert_eq!(
        game.get::<counters::Counters>(entered),
        Some(wanted.clone())
    );
    assert_eq!(
        game.mana_pool(p1),
        cards::ManaPool::EMPTY,
        "601.2g: the three Elves tapped for the announced X and the generic mana"
    );

    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([TUNDRA, LLANOWAR_ELVES, LLANOWAR_ELVES, LLANOWAR_ELVES])
            .hand([JACKED_RABBIT]),
        P2,
    ]);
    let [rabbit] = game.player(p1).cards_in(HAND).exactly::<1>(JACKED_RABBIT)?;
    let [tundra] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TUNDRA)?;
    let [elves_1, elves_2, elves_3] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(LLANOWAR_ELVES)?;
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    game.play([
        p1.cast(rabbit)
            .choose_number(2)
            .activate_ability(tundra.mana_ability(cards::ManaType::from(cards::Color::White)))
            .activate_ability(elves_1.mana_ability(cards::ManaType::from(cards::Color::Green)))
            .activate_ability(elves_2.mana_ability(cards::ManaType::from(cards::Color::Green)))
            .activate_ability(elves_3.mana_ability(cards::ManaType::from(cards::Color::Green)))
            .pass_priority(),
        p2.pass_priority(),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(JACKED_RABBIT)?;
    assert_eq!(game.get::<counters::Counters>(entered), Some(wanted));
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    Ok(())
}
