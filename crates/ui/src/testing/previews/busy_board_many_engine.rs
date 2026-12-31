use verdigris_rule_engine::testing::{FOREST, GRIZZLY_BEARS, MockGame, P1, P2};

use crate::EngineHost;

pub fn busy_board_many_engine() -> EngineHost {
    let (game, players) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS; 10]).battlefield([FOREST; 12]).hand([GRIZZLY_BEARS; 10]),
        P2.battlefield([GRIZZLY_BEARS; 10]).battlefield([FOREST; 12]).hand([FOREST; 12]),
    ]);
    EngineHost { game, players }
}

#[cfg(test)]
mod tests {
    use super::busy_board_many_engine;

    #[test]
    fn test_usage() {
        let mut host = busy_board_many_engine();
        let board = host.snapshot(0);
        assert_eq!(board.players[0].battlefield.len(), 22);
        assert_eq!(board.players[0].hand.len(), 10);
    }
}
