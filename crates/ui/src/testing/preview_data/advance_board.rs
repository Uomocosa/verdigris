use bevy::prelude::Entity;
use verdigris_rule_engine::actions;

use crate::{BoardView, View};

pub fn advance_board(board: &mut BoardView, done: &dyn Fn(&View) -> bool) {
    for _ in 0..200 {
        if done(&board.view) {
            return;
        }
        let pending = board.game.host_mut().game.pending_choice();
        if let Some(choice) = pending {
            let chooser = *choice.player();
            let seat = board
                .game
                .host_mut()
                .players
                .iter()
                .position(|player| Entity::from(*player) == chooser)
                .unwrap_or(0);
            let wanted = match &choice {
                actions::Choice::Pick(pick) => pick.count.min,
                actions::Choice::Modes(modes) => modes.count.min,
                actions::Choice::Number(_) => 1,
                actions::Choice::CombatDamage(_) => {
                    panic!("advance_board does not answer combat damage; stop at the question")
                }
                actions::Choice::Replacement(_) => {
                    panic!("advance_board cannot answer a replacement choice")
                }
            };
            if seat == 0 {
                let numbers: Vec<u32> = board
                    .view
                    .moves
                    .iter()
                    .filter(|candidate| candidate.kind != verdigris_server::MoveKind::Concede)
                    .take(usize::try_from(wanted).unwrap_or(0))
                    .map(|candidate| candidate.number)
                    .collect();
                assert!(!numbers.is_empty(), "a choice for seat 0 offers no moves");
                board.take_moves(&numbers, &[]).expect("answering the choice is accepted");
            } else {
                let seat_view = board.game.view(1);
                let numbers: Vec<u32> = seat_view
                    .moves
                    .iter()
                    .filter(|candidate| candidate.kind != verdigris_server::MoveKind::Concede)
                    .take(usize::try_from(wanted).unwrap_or(0))
                    .map(|candidate| candidate.number)
                    .collect();
                board
                    .game
                    .take(1, seat_view.revision, &numbers, &[])
                    .expect("answering the choice is accepted");
                board.refresh_from_source();
            }
            continue;
        }
        let seat = board.view.priority_seat.unwrap_or(board.view.active_seat);
        if seat == 0 {
            if board.click_by_name("Pass").is_err() {
                let pass = board
                    .view
                    .moves
                    .iter()
                    .find(|candidate| candidate.kind == verdigris_server::MoveKind::Pass)
                    .map(|candidate| candidate.number);
                match pass {
                    Some(number) => {
                        board.take_moves(&[number], &[]).expect("passing is accepted");
                    }
                    None => {
                        board.refresh_from_source();
                    }
                }
            }
        } else {
            let seat_view = board.game.view(1);
            if let Some(pass) = seat_view
                .moves
                .iter()
                .find(|candidate| candidate.kind == verdigris_server::MoveKind::Pass)
                .map(|candidate| candidate.number)
            {
                board.game.take(1, seat_view.revision, &[pass], &[]).expect("passing is accepted");
            }
            board.refresh_from_source();
        }
    }
    panic!(
        "advance_board did not reach its condition; view: {:?}",
        board.view
    );
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::{GRIZZLY_BEARS, MockGame, P1, P2};
    use verdigris_rule_engine::turns;

    use crate::testing;
    use crate::{BoardView, EngineHost, MagicMatch};

    #[test]
    fn test_usage() {
        let (game, players) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let host = EngineHost { game, players };
        let mut board = BoardView::from(MagicMatch::from_engine_host(host, 0));
        testing::advance_board(&mut board, &|view| {
            view.step == turns::Step::DeclareAttackers && view.priority_seat == Some(0)
        });
        assert_eq!(board.view.step, turns::Step::DeclareAttackers);
    }
}
