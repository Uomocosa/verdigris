#[cfg(test)]
use crate::testing;
#[cfg(test)]
use crate::turns;

#[cfg(test)]
pub fn snapshot_combat() -> Result<testing::SnapshotCombat, testing::TestError> {
    let (mut game, [p1, p2]) = testing::MockGame::new([
        testing::P1.battlefield([testing::TYPHOID_RATS]),
        testing::P2.battlefield([testing::GRIZZLY_BEARS, testing::GRIZZLY_BEARS]),
    ]);
    let [rats] = game
        .player(p1)
        .cards_in(magic_vocabulary::BATTLEFIELD)
        .exactly::<1>(testing::TYPHOID_RATS)?;
    let [blocker, bystander] = game
        .player(p2)
        .cards_in(magic_vocabulary::BATTLEFIELD)
        .exactly::<2>(testing::GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([rats]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([p1.pass_priority(), p2.declare_blockers([(blocker, rats)])])?;
    Ok(testing::SnapshotCombat {
        game,
        rats: *rats,
        blocker: *blocker,
        bystander: *bystander,
        p1,
    })
}

// no test_usage necessary
