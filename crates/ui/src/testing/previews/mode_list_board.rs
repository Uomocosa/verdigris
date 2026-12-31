use verdigris_rule_engine::HAND;
use verdigris_rule_engine::mana;
use verdigris_rule_engine::testing::{
    BARBED_LIGHTNING, FOREST, GIANT_SPIDER, GRIZZLY_BEARS, MOUNTAIN, MockGame, P1, P2,
};

use crate::BoardView;
use crate::testing;

pub fn mode_list_board() -> BoardView {
    let (mut game, players) = MockGame::new([
        P1.battlefield([MOUNTAIN, FOREST, GRIZZLY_BEARS])
            .hand([BARBED_LIGHTNING])
            .mana_pool(mana![2, R, 2]),
        P2.battlefield([GIANT_SPIDER, GRIZZLY_BEARS]),
    ]);
    let [lightning] = game
        .player(players[0])
        .cards_in(HAND)
        .exactly::<1>(BARBED_LIGHTNING)
        .expect("one Barbed Lightning");
    let _ = game.play([players[0].cast(lightning)]);
    testing::board_from(game, players)
}

#[cfg(test)]
mod tests {
    use super::mode_list_board;

    #[test]
    fn test_usage() {
        let board = mode_list_board();
        assert_eq!(board.view.players.len(), 2);
    }
}
