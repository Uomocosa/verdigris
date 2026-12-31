use verdigris_rule_engine::testing::{
    FOREST, GIANT_SPIDER, GRIZZLY_BEARS, LIGHTNING_BOLT, MOUNTAIN, MockGame, P1, P2,
};
use verdigris_rule_engine::turns;

use crate::BoardView;
use crate::testing;

pub fn attackers_board() -> BoardView {
    let (game, players) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS, GIANT_SPIDER, FOREST]).hand([
            FOREST,
            MOUNTAIN,
            GRIZZLY_BEARS,
            LIGHTNING_BOLT,
            FOREST,
            GRIZZLY_BEARS,
            LIGHTNING_BOLT,
        ]),
        P2.battlefield([FOREST, GRIZZLY_BEARS]),
    ]);
    let mut board = testing::board_from(game, players);
    testing::advance_board(&mut board, &|view| {
        view.step == turns::Step::DeclareAttackers && view.priority_seat == Some(0)
    });
    board.click_by_name("Grizzly Bears").expect("marking the first attacker");
    board.click_by_name("Giant Spider").expect("marking the second attacker");
    board
}

#[cfg(test)]
mod tests {
    use super::attackers_board;

    #[test]
    fn test_usage() {
        let board = attackers_board();
        assert_eq!(board.view.players[0].hand.len(), 7, "a full hand of seven");
        assert_eq!(board.view.players[0].battlefield.len(), 3);
    }
}
