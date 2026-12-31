use bevy::prelude::Entity;
use verdigris_rule_engine::testing::{GRIZZLY_BEARS, MockGame, P1, P2};
use verdigris_rule_engine::turns;

use crate::EngineHost;

pub fn can_attack_engine() -> EngineHost {
    let (game, players) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
    let mut host = EngineHost { game, players };
    host.game.tick();
    let [player, _] = host.players;
    for _ in 0..100 {
        let board = host.snapshot(0);
        if board.turn_number >= 3
            && board.active_player == Entity::from(player)
            && board.step == turns::Step::DeclareAttackers
        {
            break;
        }
        host.pass_all();
    }
    host
}

#[cfg(test)]
mod tests {
    use super::can_attack_engine;

    #[test]
    fn test_usage() {
        let mut host = can_attack_engine();
        let board = host.snapshot(0);
        assert!(
            board.players[0].battlefield.iter().any(verdigris_server::CardSnapshot::is_playable)
        );
    }
}
