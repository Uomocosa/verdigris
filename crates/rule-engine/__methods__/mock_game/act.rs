use bevy::prelude::Entity;

use crate::actions;
use crate::players;
use crate::testing;

pub fn act(game: &mut testing::MockGame, player: impl Into<Entity>, action: actions::Action) {
    let player = players::PlayerId(player.into());
    let _ = game.app.world_mut().write_message(actions::PlayerAction { player, action });
    game.app.update();
    let settled = game
        .app
        .world()
        .get_resource::<testing::DatalogDisagreement>()
        .is_some_and(|disagreement| disagreement.is_some());
    if !settled
        && let Err(testing::TestError::OracleDisagreement(disagreement)) =
            game.check_datalog_legality_agrees()
    {
        game.app.world_mut().insert_resource(testing::DatalogDisagreement(Some(disagreement)));
    }
}

#[cfg(test)]
mod tests {
    use crate::actions;
    use crate::testing::*;

    use super::act;

    #[test]
    fn test_usage() {
        let (mut game, [p1, ..]) = MockGame::new([P1, P2]);
        act(&mut game, p1, actions::Action::PassPriority);
        game.pass_priority_all();
        assert!(game.last_rejection().is_none());
    }
}
