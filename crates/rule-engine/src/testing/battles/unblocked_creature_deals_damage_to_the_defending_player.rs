use crate::BATTLEFIELD;
use crate::testing;
use crate::turns;

pub fn unblocked_creature_deals_damage_to_the_defending_player<
    G: testing::traits::battle::Battle,
>() -> testing::TestResult {
    let (mut game, [p1, p2]) = G::new([
        testing::P1.battlefield([testing::GRIZZLY_BEARS]),
        testing::P2.battlefield([testing::GRIZZLY_BEARS]),
    ]);
    let [bears] = game
        .as_mock_game()
        .player(p1)
        .cards_in(BATTLEFIELD)
        .exactly::<1>(testing::GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    assert_eq!(game.as_mock_game().player(p2).life(), 18);
    assert!(game.as_mock_game().card(bears).is_in(BATTLEFIELD).of(p1));
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::testing::{MockGame, TestResult};

    use super::unblocked_creature_deals_damage_to_the_defending_player;

    #[test]
    fn test_usage() -> TestResult {
        let result = unblocked_creature_deals_damage_to_the_defending_player::<MockGame>();
        assert!(result.is_ok());
        result
    }
}
