use crate::BATTLEFIELD;
use crate::damage;
use crate::testing;
use crate::turns;

pub fn a_blocked_creature_divides_its_damage_among_its_blockers<
    G: testing::traits::battle::Battle,
>() -> testing::TestResult {
    let (mut game, [p1, p2]) = G::new([
        testing::P1.battlefield([testing::GRIZZLY_BEARS]),
        testing::P2.battlefield([testing::DARKSTEEL_MYR, testing::DARKSTEEL_MYR]),
    ]);
    let [bears] = game
        .as_mock_game()
        .player(p1)
        .cards_in(BATTLEFIELD)
        .exactly::<1>(testing::GRIZZLY_BEARS)?;
    let [myr_1, myr_2] = game
        .as_mock_game()
        .player(p2)
        .cards_in(BATTLEFIELD)
        .exactly::<2>(testing::DARKSTEEL_MYR)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([
        p1.pass_priority(),
        p2.declare_blockers([(myr_1, bears), (myr_2, bears)]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
    ])?;

    game.play([p1.assign_combat_damage([(myr_1.into(), 1), (myr_2.into(), 1)])])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert_eq!(
        game.as_mock_game().get::<damage::Damage>(myr_1),
        Some(damage::Damage(1))
    );
    assert_eq!(
        game.as_mock_game().get::<damage::Damage>(myr_2),
        Some(damage::Damage(1))
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::testing::{MockGame, TestResult};

    use super::a_blocked_creature_divides_its_damage_among_its_blockers;

    #[test]
    fn test_usage() -> TestResult {
        let result = a_blocked_creature_divides_its_damage_among_its_blockers::<MockGame>();
        assert!(result.is_ok());
        result
    }
}
