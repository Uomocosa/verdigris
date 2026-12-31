use verdigris_rule_engine::testing::{FOREST, GRIZZLY_BEARS, MockGame, P1, P2};

use crate::EngineHost;

pub fn motion_land_engine() -> EngineHost {
    let (mut game, players) = MockGame::new([
        P1.battlefield([FOREST, FOREST, FOREST, GRIZZLY_BEARS]).hand([FOREST]),
        P2,
    ]);
    game.tick();
    EngineHost { game, players }
}

#[cfg(test)]
mod tests {
    use super::motion_land_engine;

    #[test]
    fn test_usage() {
        let mut host = motion_land_engine();
        let board = host.snapshot(0);
        assert!(board.players[0].hand.iter().any(|card| card.name() == "Forest"));
        assert_eq!(board.players[0].battlefield.len(), 4);
    }
}
