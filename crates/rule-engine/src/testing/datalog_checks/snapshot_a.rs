#[cfg(test)]
use crate::mana;
#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn snapshot_a() -> Result<testing::SnapshotA, testing::TestError> {
    let (mut game, [p1, p2]) = testing::MockGame::new([
        testing::P1
            .battlefield([
                testing::GRIZZLY_BEARS,
                testing::LLANOWAR_ELVES,
                testing::AZUSA_LOST_BUT_SEEKING,
            ])
            .battlefield_tapped([testing::WIND_DRAKE])
            .hand([testing::FOREST, testing::SPIKE_FEEDER])
            .graveyard([testing::WALKING_CORPSE])
            .mana_pool(mana![1, G, G]),
        testing::P2.battlefield([testing::WATCHWOLF]).life(10),
    ]);
    let [bears] = game
        .player(p1)
        .cards_in(magic_vocabulary::BATTLEFIELD)
        .exactly::<1>(testing::GRIZZLY_BEARS)?;
    let [elves] = game
        .player(p1)
        .cards_in(magic_vocabulary::BATTLEFIELD)
        .exactly::<1>(testing::LLANOWAR_ELVES)?;
    let [azusa] = game
        .player(p1)
        .cards_in(magic_vocabulary::BATTLEFIELD)
        .exactly::<1>(testing::AZUSA_LOST_BUT_SEEKING)?;
    let [drake] = game
        .player(p1)
        .cards_in(magic_vocabulary::BATTLEFIELD)
        .exactly::<1>(testing::WIND_DRAKE)?;
    let [wolf] =
        game.player(p2).cards_in(magic_vocabulary::BATTLEFIELD).exactly::<1>(testing::WATCHWOLF)?;
    let [forest] =
        game.player(p1).cards_in(magic_vocabulary::HAND).exactly::<1>(testing::FOREST)?;
    let [corpse] = game
        .player(p1)
        .cards_in(magic_vocabulary::GRAVEYARD)
        .exactly::<1>(testing::WALKING_CORPSE)?;
    let [feeder] =
        game.player(p1).cards_in(magic_vocabulary::HAND).exactly::<1>(testing::SPIKE_FEEDER)?;
    game.play([p1.cast(feeder).pass_priority(), p2.pass_priority()])?;
    let [feeder] = game
        .player(p1)
        .cards_in(magic_vocabulary::BATTLEFIELD)
        .exactly::<1>(testing::SPIKE_FEEDER)?;
    game.pass_priority()?;
    assert_eq!(
        game.priority_player(),
        Some(p2.id),
        "one pass after the feeder resolves hands priority to P2"
    );
    Ok(testing::SnapshotA {
        game,
        bears: *bears,
        elves: *elves,
        azusa: *azusa,
        drake: *drake,
        wolf: *wolf,
        forest: *forest,
        corpse: *corpse,
        feeder: *feeder,
        p1,
        p2,
    })
}

// no test_usage necessary
