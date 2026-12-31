use crate::BATTLEFIELD;
use crate::HAND;
use crate::mana;
use crate::testing;
use crate::turns;

pub fn duel<G: testing::traits::battle::Battle>() -> testing::TestResult {
    let (mut game, [p1, p2]) = G::new([
        testing::P1
            .battlefield([testing::COLOSSAL_DREADMAW, testing::GRIZZLY_BEARS])
            .hand([testing::LIGHTNING_BOLT])
            .mana_pool(mana![R]),
        testing::P2.battlefield([testing::GRIZZLY_BEARS, testing::GRIZZLY_BEARS]).life(5),
    ]);
    let [bolt] =
        game.as_mock_game().player(p1).cards_in(HAND).exactly::<1>(testing::LIGHTNING_BOLT)?;
    let [dreadmaw] = game
        .as_mock_game()
        .player(p1)
        .cards_in(BATTLEFIELD)
        .exactly::<1>(testing::COLOSSAL_DREADMAW)?;
    let [bear] = game
        .as_mock_game()
        .player(p1)
        .cards_in(BATTLEFIELD)
        .exactly::<1>(testing::GRIZZLY_BEARS)?;
    let [blocker_1, blocker_2] = game
        .as_mock_game()
        .player(p2)
        .cards_in(BATTLEFIELD)
        .exactly::<2>(testing::GRIZZLY_BEARS)?;

    game.play([
        p1.cast(bolt).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(game.as_mock_game().player(p2).life(), 2);

    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([dreadmaw, bear]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
        p1.pass_priority(),
        p2.declare_blockers([(blocker_1, dreadmaw), (blocker_2, dreadmaw)]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
    ])?;
    game.play([p1.assign_combat_damage([
        (blocker_1.into(), 2),
        (blocker_2.into(), 2),
        (p2.into(), 2),
    ])])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert!(game.as_mock_game().card(dreadmaw).is_in(BATTLEFIELD).of(p1));
    assert!(game.as_mock_game().has_lost(p2));
    assert!(game.as_mock_game().has_won(p1));
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::testing::{MockGame, TestResult};

    use super::duel;

    #[test]
    fn test_usage() -> TestResult {
        let result = duel::<MockGame>();
        assert!(result.is_ok(), "{result:?}");
        result
    }
}
