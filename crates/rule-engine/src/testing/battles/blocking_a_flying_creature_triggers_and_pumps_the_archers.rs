use crate::BATTLEFIELD;
use crate::pt;
use crate::testing;
use crate::turns;

pub fn blocking_a_flying_creature_triggers_and_pumps_the_archers<
    G: testing::traits::battle::Battle,
>() -> testing::TestResult {
    let (mut game, [p1, p2]) = G::new_on_turn(
        2,
        turns::Step::Untap,
        [
            testing::P1.battlefield([testing::EZURIS_ARCHERS]),
            testing::P2.active().battlefield([testing::WIND_DRAKE]),
        ],
    );
    let [archers] = game
        .as_mock_game()
        .player(p1)
        .cards_in(BATTLEFIELD)
        .exactly::<1>(testing::EZURIS_ARCHERS)?;
    let [drake] =
        game.as_mock_game().player(p2).cards_in(BATTLEFIELD).exactly::<1>(testing::WIND_DRAKE)?;
    game.play([
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.declare_attackers([drake]),
    ])?;
    game.play([
        p2.pass_to(turns::Step::DeclareBlockers),
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_priority(),
        p1.declare_blockers([(archers, drake)]),
    ])?;

    assert!(game.as_mock_game().trigger_sources().contains(&archers.into()));
    assert_eq!(game.as_mock_game().pt(archers), Some(pt!(1, 2)));

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.as_mock_game_mut().pass_priority()?;

    assert_eq!(game.as_mock_game().pt(archers), Some(pt!(4, 2)));
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::testing::{MockGame, TestResult};

    use super::blocking_a_flying_creature_triggers_and_pumps_the_archers;

    #[test]
    fn test_usage() -> TestResult {
        let result = blocking_a_flying_creature_triggers_and_pumps_the_archers::<MockGame>();
        assert!(result.is_ok());
        result
    }
}
