#[cfg(test)]
use crate::BATTLEFIELD;
use crate::COMMAND_ZONE;
use crate::GRAVEYARD;
use crate::HAND;
use crate::mana;
use crate::testing::*;

#[test]
fn a_partner_pair_begins_in_the_command_zone_and_each_can_be_cast() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.commanders([ROGRAKH_SON_OF_ROHGAHH, ISHAI_OJUTAI_DRAGONSLAYER])
            .mana_pool(mana![2, W, U]),
        P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
    ]);
    let [rograkh] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(ROGRAKH_SON_OF_ROHGAHH)?;
    let [ishai] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(ISHAI_OJUTAI_DRAGONSLAYER)?;
    let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

    game.play([p1.cast(rograkh).pass_priority()])?;
    game.pass_priority_all()?;
    game.play([p1.cast(ishai).pass_priority()])?;
    game.pass_priority_all()?;
    assert!(
        game.moved(rograkh).to(BATTLEFIELD).of(p1),
        "702.124h: a card with partner may be designated a commander"
    );
    assert!(
        game.moved(ishai).to(BATTLEFIELD).of(p1),
        "702.124b: both commanders begin in the command zone"
    );

    game.play([
        p1.pass_priority(),
        p2.cast(bolt).targeting(p1).pass_priority(),
    ])?;
    game.pass_priority_all()?;
    let [ishai] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ISHAI_OJUTAI_DRAGONSLAYER)?;
    assert_eq!(
        game.pt(ishai),
        Some(crate::pt!(2, 2)),
        "Ishai: whenever an opponent casts a spell, put a +1/+1 counter on Ishai"
    );
    Ok(())
}

#[test]
fn partner_commanders_are_taxed_independently() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.commanders([GRIZZLY_BEARS, GRIZZLY_BEARS]).mana_pool(mana![2, G, G]),
        P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
    ]);
    let [commander_1, commander_2] =
        game.player(p1).cards_in(COMMAND_ZONE).exactly::<2>(GRIZZLY_BEARS)?;
    let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

    game.play([p1.cast(commander_1).pass_priority(), p2.pass_priority()])?;
    let [commander_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.pass_priority(),
        p2.cast(bolt).targeting(commander_1).pass_priority(),
    ])?;
    game.play([p1.pass_priority()])?;
    let [buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.choose([buried])])?;

    game.play([p1.cast(commander_2).pass_priority(), p2.pass_priority()])?;
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "702.124d: when casting a commander with partner, ignore how many times the other commander has been cast"
    );
    let _ = commander_1;
    Ok(())
}
