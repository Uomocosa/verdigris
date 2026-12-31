use crate::GRAVEYARD;
use crate::HAND;
use crate::mana;
use crate::testing;

pub fn red_elemental_blast_counters_a_blue_spell_in_its_first_mode<
    G: testing::traits::battle::Battle,
>() -> testing::TestResult {
    let (mut game, [p1, p2]) = G::new([
        testing::P1
            .hand([testing::DIVINATION, testing::RED_ELEMENTAL_BLAST])
            .mana_pool(mana![2, U, R]),
        testing::P2,
    ]);
    let [divination] =
        game.as_mock_game().player(p1).cards_in(HAND).exactly::<1>(testing::DIVINATION)?;
    let [blast] =
        game.as_mock_game().player(p1).cards_in(HAND).exactly::<1>(testing::RED_ELEMENTAL_BLAST)?;
    game.play([p1.cast(divination)])?;
    let [divination_on_stack] = game.as_mock_game().stack().exactly::<1>(testing::DIVINATION)?;
    game.play([
        p1.cast(blast).choose_modes(&[0]).targeting(divination_on_stack),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    assert!(game.as_mock_game().moved(divination).to(GRAVEYARD).of(p1));
    assert!(game.as_mock_game().moved(blast).to(GRAVEYARD).of(p1));
    assert!(game.as_mock_game().player(p1).cards_in(HAND).has_no(testing::DIVINATION));
    assert_eq!(game.as_mock_game().stack().count(), 0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::testing::{MockGame, TestResult};

    use super::red_elemental_blast_counters_a_blue_spell_in_its_first_mode;

    #[test]
    fn test_usage() -> TestResult {
        let result = red_elemental_blast_counters_a_blue_spell_in_its_first_mode::<MockGame>();
        assert!(result.is_ok());
        result
    }
}
