use crate::BATTLEFIELD;
use crate::GRAVEYARD;
use crate::HAND;
use crate::mana;
use crate::testing;
use crate::turns;

pub fn lightning_bolt_marks_damage_and_destroys_the_creature<G: testing::traits::battle::Battle>()
-> testing::TestResult {
    let (mut game, [p1, p2]) = G::new_on_turn(
        1,
        turns::Step::PrecombatMain,
        [
            testing::P1.battlefield([testing::WALKING_CORPSE]),
            testing::P2.active().hand([testing::LIGHTNING_BOLT]).mana_pool(mana![R]),
        ],
    );
    let [corpse] = game
        .as_mock_game()
        .player(p1)
        .cards_in(BATTLEFIELD)
        .exactly::<1>(testing::WALKING_CORPSE)?;
    let [bolt] =
        game.as_mock_game().player(p2).cards_in(HAND).exactly::<1>(testing::LIGHTNING_BOLT)?;
    game.play([
        p2.cast(bolt).targeting(corpse).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.as_mock_game().moved(corpse).to(GRAVEYARD).of(p1));
    assert_eq!(game.as_mock_game().life(p1), 20);
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::testing::{MockGame, TestResult};

    use super::lightning_bolt_marks_damage_and_destroys_the_creature;

    #[test]
    fn test_usage() -> TestResult {
        let result = lightning_bolt_marks_damage_and_destroys_the_creature::<MockGame>();
        assert!(result.is_ok());
        result
    }
}
