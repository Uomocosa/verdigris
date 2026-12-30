use crate::cards;
use crate::counters;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, HAND};

#[test]
fn tamiyo_cast_paying_life_for_the_phyrexian_symbol_enters_with_two_fewer_loyalty_counters()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([TAMIYO_COMPLEATED_SAGE]).mana_pool(mana![2, G, U]),
        P2,
    ]);
    let [tamiyo] = game.player(p1).cards_in(HAND).exactly::<1>(TAMIYO_COMPLEATED_SAGE)?;
    game.play([p1.cast(tamiyo).pass_priority(), p2.pass_priority()])?;

    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TAMIYO_COMPLEATED_SAGE)?;
    let mut expected = counters::Counters::default();
    expected.add(magic_vocabulary::LOYALTY, 3);
    assert_eq!(
        game.get::<counters::Counters>(entered),
        Some(expected),
        "702.150a: compleated enters with that many loyalty counters minus two for each Phyrexian mana symbol paid with life"
    );
    assert_eq!(
        game.life(p1),
        18,
        "107.4f: the Phyrexian symbol was paid with 2 life"
    );
    assert_eq!(
        game.mana_pool(p1),
        cards::ManaPool::EMPTY,
        "601.2h: the rest of the cost is paid with mana"
    );
    Ok(())
}

#[test]
fn tamiyo_cast_announcing_life_for_the_hybrid_phyrexian_symbol_enters_with_three_loyalty()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([TAMIYO_COMPLEATED_SAGE]).mana_pool(mana![2, G, G, U]),
        P2,
    ]);
    let [tamiyo] = game.player(p1).cards_in(HAND).exactly::<1>(TAMIYO_COMPLEATED_SAGE)?;
    game.play([
        p1.cast(tamiyo).choose_number(1).pass_priority(),
        p2.pass_priority(),
    ])?;

    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TAMIYO_COMPLEATED_SAGE)?;
    let mut expected = counters::Counters::default();
    expected.add(magic_vocabulary::LOYALTY, 3);
    assert_eq!(
        game.get::<counters::Counters>(entered),
        Some(expected),
        "702.150a/107.4f: even with the mana in the pool, paying life for the hybrid Phyrexian symbol takes two loyalty counters off"
    );
    assert_eq!(game.life(p1), 18);
    assert_eq!(
        game.mana_pool(p1),
        mana![G],
        "601.2h: the rest of the cost is paid with mana"
    );
    Ok(())
}

#[test]
fn nissa_cast_paying_life_for_both_phyrexian_symbols_enters_with_four_fewer_loyalty() -> TestResult
{
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([NISSA_ASCENDED_ANIMIST]).mana_pool(mana![3, G, G, G, G]),
        P2,
    ]);
    let [nissa] = game.player(p1).cards_in(HAND).exactly::<1>(NISSA_ASCENDED_ANIMIST)?;
    game.play([
        p1.cast(nissa).choose_number(2).pass_priority(),
        p2.pass_priority(),
    ])?;

    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NISSA_ASCENDED_ANIMIST)?;
    let mut expected = counters::Counters::default();
    expected.add(magic_vocabulary::LOYALTY, 3);
    assert_eq!(
        game.get::<counters::Counters>(entered),
        Some(expected),
        "702.150a: minus two loyalty counters for each of the two Phyrexian symbols paid with life"
    );
    assert_eq!(
        game.life(p1),
        16,
        "107.4f: 2 life for each Phyrexian symbol"
    );
    assert_eq!(game.mana_pool(p1), mana![G, G]);
    Ok(())
}
