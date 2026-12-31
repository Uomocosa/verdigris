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
    game.recorded_actions.push(testing::RecordedAction {
        player: *player,
        action: action.clone(),
    });
    game.app.world_mut().write_message(actions::PlayerAction { player, action }).ok_or_else(
        || testing::TestError::ActionNotSent(String::from("PlayerAction message was not recorded")),
    )?;
    game.app.update();
    Ok(())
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
