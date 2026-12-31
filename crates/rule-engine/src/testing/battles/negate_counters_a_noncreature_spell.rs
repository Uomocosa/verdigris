use crate::GRAVEYARD;
use crate::HAND;
use crate::mana;
use crate::testing;

pub fn negate_counters_a_noncreature_spell<G: testing::traits::battle::Battle>()
-> testing::TestResult {
    let (mut game, [p1, p2]) = G::new([
        testing::P1.hand([testing::LIGHTNING_BOLT]).mana_pool(mana![R]),
        testing::P2.hand([testing::NEGATE]).mana_pool(mana![1, U]),
    ]);
    let [bolt] =
        game.as_mock_game().player(p1).cards_in(HAND).exactly::<1>(testing::LIGHTNING_BOLT)?;
    let [negate] = game.as_mock_game().player(p2).cards_in(HAND).exactly::<1>(testing::NEGATE)?;

    game.play([p1.cast(bolt).targeting(p2).pass_priority()])?;
    let [bolt_on_stack] = game.as_mock_game().stack().exactly::<1>(testing::LIGHTNING_BOLT)?;
    game.play([
        p2.cast(negate).targeting(bolt_on_stack).pass_priority(),
        p1.pass_priority(),
    ])?;

    assert_eq!(game.as_mock_game().life(p2), 20);
    assert!(game.as_mock_game().moved(bolt).to(GRAVEYARD).of(p1));
    assert!(game.as_mock_game().moved(negate).to(GRAVEYARD).of(p2));
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::testing::{MockGame, TestResult};

    use super::negate_counters_a_noncreature_spell;

    #[test]
    fn test_usage() -> TestResult {
        let result = negate_counters_a_noncreature_spell::<MockGame>();
        assert!(result.is_ok());
        result
    }
}
