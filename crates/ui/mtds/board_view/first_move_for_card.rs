use verdigris_server::MoveKind;

use crate::View;

pub fn first_move_for_card(board: &View, card: u64) -> Option<u32> {
    board
        .moves
        .iter()
        .find(|candidate| {
            candidate.card == Some(card)
                && candidate.kind != MoveKind::Pass
                && candidate.kind != MoveKind::Concede
        })
        .map(|candidate| candidate.number)
}

// no test_usage necessary
