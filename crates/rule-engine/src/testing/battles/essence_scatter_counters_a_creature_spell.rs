use crate::GRAVEYARD;
use crate::HAND;
use crate::mana;
use crate::testing;

pub fn essence_scatter_counters_a_creature_spell<G: testing::traits::battle::Battle>()
-> testing::TestResult {
    let (mut game, [p1, p2]) = G::new([
        testing::P1.hand([testing::GRIZZLY_BEARS]).mana_pool(mana![1, G]),
        testing::P2.hand([testing::ESSENCE_SCATTER]).mana_pool(mana![1, U]),
    ]);
    let [bears] =
        game.as_mock_game().player(p1).cards_in(HAND).exactly::<1>(testing::GRIZZLY_BEARS)?;
    let [scatter] =
        game.as_mock_game().player(p2).cards_in(HAND).exactly::<1>(testing::ESSENCE_SCATTER)?;

    game.play([p1.cast(bears).pass_priority()])?;
    let [bears_on_stack] = game.as_mock_game().stack().exactly::<1>(testing::GRIZZLY_BEARS)?;
    game.play([
        p2.cast(scatter).targeting(bears_on_stack).pass_priority(),
        p1.pass_priority(),
    ])?;

    assert!(game.as_mock_game().moved(bears).to(GRAVEYARD).of(p1));
    assert!(game.as_mock_game().moved(scatter).to(GRAVEYARD).of(p2));
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::testing::{MockGame, TestResult};

    use super::essence_scatter_counters_a_creature_spell;

    #[test]
    fn test_usage() -> TestResult {
        let result = essence_scatter_counters_a_creature_spell::<MockGame>();
        assert!(result.is_ok());
        result
    }
}
