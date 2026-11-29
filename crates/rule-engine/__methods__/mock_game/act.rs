use bevy::prelude::Entity;

use crate::actions;
use crate::players;
use crate::testing;

pub fn act(
    game: &mut testing::MockGame,
    player: impl Into<Entity>,
    action: actions::Action,
) -> testing::TestResult {
    let player = players::PlayerId(player.into());
    let _ = game.app.world_mut().write_message(actions::PlayerAction { player, action });
    game.app.update();
    game.check_datalog_legality_agrees()?;
    game.check_datalog_legal_actions_agree()
}

#[cfg(test)]
mod tests {
    use crate::actions;
    use crate::testing::*;

    use super::act;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1, P2]);
        act(&mut game, p1, actions::Action::PassPriority)?;
        game.pass_priority_all()?;
        assert!(game.last_rejection().is_none());
        Ok(())
    }
}
