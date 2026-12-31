use verdigris_rule_engine::testing::{
    FOREST, GIANT_SPIDER, GRIZZLY_BEARS, LLANOWAR_ELVES, MOUNTAIN, MockGame, P1, P2,
};
use verdigris_rule_engine::turns;

use crate::BoardView;
use crate::testing;

pub fn card_list_board() -> BoardView {
    let (game, players) = MockGame::new([
        P1.battlefield([LLANOWAR_ELVES, FOREST, GRIZZLY_BEARS, MOUNTAIN]),
        P2.battlefield([GIANT_SPIDER, GRIZZLY_BEARS]),
    ]);
    let mut board = testing::board_from(game, players);
    testing::advance_board(&mut board, &|view| {
        view.step == turns::Step::DeclareAttackers && view.priority_seat == Some(0)
    });
    let elves = board.view.players[0]
        .battlefield
        .iter()
        .find(|card| card.name() == "Llanowar Elves")
        .expect("the Elves")
        .id;
    board.card_menu = Some(elves);
    board
}

#[cfg(test)]
mod tests {
    use super::card_list_board;

    #[test]
    fn test_usage() {
        let board = card_list_board();
        assert_eq!(board.view.players.len(), 2);
    }
}
