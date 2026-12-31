use verdigris_rule_engine::HAND;
use verdigris_rule_engine::mana;
use verdigris_rule_engine::testing::{
    CHILD_OF_NIGHT, FOREST, GIANT_SPIDER, GRIZZLY_BEARS, LIGHTNING_BOLT, MOUNTAIN, MockGame, P1, P2,
};

use crate::BoardView;
use crate::testing;

pub fn target_question_board() -> BoardView {
    let (mut game, players) = MockGame::new([
        P1.battlefield([MOUNTAIN, MOUNTAIN, FOREST, GRIZZLY_BEARS])
            .hand([LIGHTNING_BOLT])
            .mana_pool(mana![R]),
        P2.battlefield([GIANT_SPIDER, GRIZZLY_BEARS, CHILD_OF_NIGHT]),
    ]);
    let [bolt] =
        game.player(players[0]).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT).expect("one Bolt");
    let _ = game.play([players[0].cast(bolt)]);
    testing::board_from(game, players)
}

#[cfg(test)]
mod tests {
    use super::target_question_board;

    #[test]
    fn test_usage() {
        let board = target_question_board();
        assert_eq!(board.view.players.len(), 2);
    }
}
