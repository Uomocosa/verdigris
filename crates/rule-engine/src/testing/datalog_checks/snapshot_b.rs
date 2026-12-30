#[cfg(test)]
use crate::mana;
#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn snapshot_b() -> Result<testing::SnapshotB, testing::TestError> {
    let (mut game, [p1, p2]) = testing::MockGame::new([
        testing::P1
            .battlefield([testing::GRIZZLY_BEARS])
            .hand([testing::LIGHTNING_BOLT])
            .mana_pool(mana![R]),
        testing::P2,
    ]);
    let [bears] = game
        .player(p1)
        .cards_in(magic_vocabulary::BATTLEFIELD)
        .exactly::<1>(testing::GRIZZLY_BEARS)?;
    let [bolt] =
        game.player(p1).cards_in(magic_vocabulary::HAND).exactly::<1>(testing::LIGHTNING_BOLT)?;
    game.play([p1.cast(bolt).targeting(p2)])?;
    let [bolt] = game.stack().exactly::<1>(testing::LIGHTNING_BOLT)?;
    Ok(testing::SnapshotB {
        game,
        bolt: *bolt,
        bears: *bears,
        p1,
        p2,
    })
}

// no test_usage necessary
