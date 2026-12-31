use crate::BATTLEFIELD;
use crate::GRAVEYARD;
use bevy::ecs::system::RunSystemOnce;

use crate::HAND;
use crate::keywords;
use crate::mana;
use crate::rules;
use crate::testing;

pub fn jump_grants_flying_until_end_of_turn<G: testing::traits::battle::Battle>()
-> testing::TestResult {
    let (mut game, [p1, p2]) = G::new([
        testing::P1.hand([testing::JUMP]).battlefield([testing::GRIZZLY_BEARS]).mana_pool(mana![U]),
        testing::P2,
    ]);
    let [jump] = game.as_mock_game().player(p1).cards_in(HAND).exactly::<1>(testing::JUMP)?;
    let [bears] = game
        .as_mock_game()
        .player(p1)
        .cards_in(BATTLEFIELD)
        .exactly::<1>(testing::GRIZZLY_BEARS)?;
    game.play([
        p1.cast(jump).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.as_mock_game_mut().pass_priority()?;
    let ran =
        game.as_mock_game_mut().app.world_mut().run_system_once(move |answers: rules::Rules| {
            assert!(
                answers
                    .characteristics(*bears, false)
                    .keywords
                    .iter()
                    .any(|keyword| keyword.id == keywords::FLYING)
            );
        });
    assert!(ran.is_ok());
    assert!(game.as_mock_game().moved(jump).to(GRAVEYARD).of(p1));
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::testing::{MockGame, TestResult};

    use super::jump_grants_flying_until_end_of_turn;

    #[test]
    fn test_usage() -> TestResult {
        let result = jump_grants_flying_until_end_of_turn::<MockGame>();
        assert!(result.is_ok());
        result
    }
}
