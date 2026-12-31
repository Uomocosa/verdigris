use verdigris_rule_engine::testing::{
    COLOSSAL_DREADMAW, FOREST, GIANT_SPIDER, GRIZZLY_BEARS, MOUNTAIN, MockGame, P1, P2,
};
use verdigris_rule_engine::turns;

use crate::BoardView;
use crate::testing;

pub fn blockers_board() -> BoardView {
    let (game, players) = MockGame::new([
        P1.battlefield([GIANT_SPIDER, GRIZZLY_BEARS, FOREST, MOUNTAIN]),
        P2.battlefield([COLOSSAL_DREADMAW, GIANT_SPIDER, GRIZZLY_BEARS]),
    ]);
    let mut board = testing::board_from(game, players);
    testing::advance_board(&mut board, &|view| {
        view.step == turns::Step::DeclareAttackers
            && view.priority_seat == Some(1)
            && view.active_seat == 1
    });
    let theirs = board.game.view(1);
    let dreadmaw = theirs.players[1]
        .battlefield
        .iter()
        .find(|card| card.name() == "Colossal Dreadmaw")
        .expect("the Dreadmaw")
        .id;
    let attack = theirs
        .moves
        .iter()
        .find(|candidate| candidate.card == Some(dreadmaw))
        .expect("the Dreadmaw can attack")
        .number;
    board.game.take(1, theirs.revision, &[attack], &[]).expect("the opponent attacks");
    board.refresh_from_source();
    testing::advance_board(&mut board, &|view| {
        view.step == turns::Step::DeclareBlockers && view.priority_seat == Some(0)
    });
    board.click_by_name("Giant Spider").expect("clicking the first blocker");
    board.click_by_name("Colossal Dreadmaw").expect("clicking the attacker it blocks");
    board.click_by_name("Grizzly Bears").expect("clicking the second blocker");
    board.click_by_name("Colossal Dreadmaw").expect("clicking the attacker it blocks");
    board
}

#[cfg(test)]
mod tests {
    use super::blockers_board;

    #[test]
    fn test_usage() {
        let board = blockers_board();
        assert_eq!(board.view.players.len(), 2);
    }
}
