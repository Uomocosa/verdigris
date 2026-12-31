use verdigris_rule_engine::testing::MockGame;

use crate::{BoardView, EngineHost, MagicMatch};

pub fn board_from(
    game: MockGame,
    players: [verdigris_rule_engine::testing::TestPlayer; 2],
) -> BoardView {
    let host = EngineHost { game, players };
    BoardView::from(MagicMatch::from_engine_host(host, 0))
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::{GRIZZLY_BEARS, MockGame, P1, P2};

    use crate::testing;

    #[test]
    fn test_usage() {
        let (game, players) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let board = testing::board_from(game, players);
        assert_eq!(board.view.players.len(), 2);
    }
}
