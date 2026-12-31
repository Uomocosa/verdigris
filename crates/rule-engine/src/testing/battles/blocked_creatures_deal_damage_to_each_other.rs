use crate::BATTLEFIELD;
use crate::GRAVEYARD;
use crate::testing;
use crate::turns;

pub fn blocked_creatures_deal_damage_to_each_other<G: testing::traits::battle::Battle>()
-> testing::TestResult {
    let (mut game, [p1, p2]) = G::new([
        testing::P1.battlefield([testing::TYPHOID_RATS]),
        testing::P2.battlefield([testing::GRIZZLY_BEARS]),
    ]);
    let [rats] =
        game.as_mock_game().player(p1).cards_in(BATTLEFIELD).exactly::<1>(testing::TYPHOID_RATS)?;
    let [bears] = game
        .as_mock_game()
        .player(p2)
        .cards_in(BATTLEFIELD)
        .exactly::<1>(testing::GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([rats]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([p1.pass_priority(), p2.declare_blockers([(bears, rats)])])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    assert!(game.as_mock_game().moved(rats).to(GRAVEYARD).of(p1));
    assert!(game.as_mock_game().moved(bears).to(GRAVEYARD).of(p2));
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::testing::{MockGame, TestResult};

    use super::blocked_creatures_deal_damage_to_each_other;

    #[test]
    fn test_usage() -> TestResult {
        let result = blocked_creatures_deal_damage_to_each_other::<MockGame>();
        assert!(result.is_ok());
        result
    }
}
