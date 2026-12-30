#[cfg(test)]
use crate::testing;
#[cfg(test)]
use crate::turns;

#[cfg(test)]
pub fn snapshot_a_prime() -> Result<testing::SnapshotAPrime, testing::TestError> {
    let (game, [p1, p2]) = testing::MockGame::builder().turn(2, turns::Step::Upkeep).players([
        testing::P1.battlefield([testing::GRIZZLY_BEARS]),
        testing::P2.battlefield([testing::WATCHWOLF]),
    ]);
    let [bears] = game
        .player(p1)
        .cards_in(magic_vocabulary::BATTLEFIELD)
        .exactly::<1>(testing::GRIZZLY_BEARS)?;
    let [wolf] =
        game.player(p2).cards_in(magic_vocabulary::BATTLEFIELD).exactly::<1>(testing::WATCHWOLF)?;
    Ok(testing::SnapshotAPrime {
        game,
        bears: *bears,
        wolf: *wolf,
        p1,
        p2,
    })
}

// no test_usage necessary
