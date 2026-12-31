use verdigris_server::MoveKind;

use crate::BoardView;

pub fn number_of_kind(view: &BoardView, kind: &MoveKind) -> Option<u32> {
    view.view
        .moves
        .iter()
        .find(|candidate| &candidate.kind == kind)
        .map(|candidate| candidate.number)
}

// no test_usage necessary
