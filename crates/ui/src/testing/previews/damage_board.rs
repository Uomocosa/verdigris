use verdigris_rule_engine::testing::{
    CHILD_OF_NIGHT, COLOSSAL_DREADMAW, FOREST, GIANT_SPIDER, GRIZZLY_BEARS, MOUNTAIN, MockGame, P1,
    P2,
};
use verdigris_rule_engine::turns;

use crate::BoardView;
use crate::testing;

pub fn damage_board() -> BoardView {
    let (game, players) = MockGame::new([
        P1.battlefield([COLOSSAL_DREADMAW, FOREST, GRIZZLY_BEARS, MOUNTAIN]),
        P2.battlefield([GIANT_SPIDER, GRIZZLY_BEARS, CHILD_OF_NIGHT]),
    ]);
    let mut board = testing::board_from(game, players);
    testing::advance_board(&mut board, &|view| {
        view.step == turns::Step::DeclareAttackers && view.priority_seat == Some(0)
    });
    board.click_by_name("Colossal Dreadmaw").expect("marking the attacker");
    board.click_by_name("Attack").expect("declaring the attacker");
    testing::advance_board(&mut board, &|view| {
        view.step == turns::Step::DeclareBlockers && view.priority_seat == Some(1)
    });
    let theirs = board.game.view(1);
    let blockers: Vec<u32> = theirs
        .moves
        .iter()
        .filter(|candidate| candidate.text.contains("Block Colossal Dreadmaw with"))
        .map(|candidate| candidate.number)
        .collect();
    board.game.take(1, theirs.revision, &blockers, &[]).expect("the opponent blocks");
    board.refresh_from_source();
    testing::advance_board(&mut board, &|view| view.question.is_some());
    board
}

#[cfg(test)]
mod tests {
    use super::damage_board;

    #[test]
    fn test_usage() {
        let board = damage_board();
        assert_eq!(board.view.players.len(), 2);
    }
}
