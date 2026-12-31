use verdigris_rule_engine::HAND;
use verdigris_rule_engine::mana;
use verdigris_rule_engine::testing::{
    CHILD_OF_NIGHT, FOREST, GIANT_SPIDER, GRIZZLY_BEARS, LIGHTNING_BOLT, MOUNTAIN, MockGame, P1, P2,
};

use crate::BoardView;
use crate::testing;

pub fn stack_board() -> BoardView {
    let (mut game, players) = MockGame::new([
        P1.battlefield([MOUNTAIN, MOUNTAIN, FOREST, GRIZZLY_BEARS])
            .hand([LIGHTNING_BOLT, LIGHTNING_BOLT])
            .mana_pool(mana![R, R]),
        P2.battlefield([GIANT_SPIDER, GRIZZLY_BEARS, CHILD_OF_NIGHT]),
    ]);
    let [first, second] =
        game.player(players[0]).cards_in(HAND).exactly::<2>(LIGHTNING_BOLT).expect("two Bolts");
    let [bears] = game
        .player(players[1])
        .cards_in(verdigris_rule_engine::BATTLEFIELD)
        .exactly::<1>(GRIZZLY_BEARS)
        .expect("one Bears");
    let _ = game.play([
        players[0].cast(first).targeting(bears),
        players[0].cast(second).targeting(players[1]),
    ]);
    testing::board_from(game, players)
}

#[cfg(test)]
mod tests {
    use super::stack_board;

    #[test]
    fn test_usage() {
        let board = stack_board();
        assert_eq!(board.view.players.len(), 2);
    }
}
