use verdigris_server::MoveKind;

use crate::BoardView;

pub fn activate_blocker_click(
    view: &mut BoardView,
    card: u64,
    blocker_moves: &[verdigris_server::NumberedMove],
) {
    if let Some(pending) = view.pending_blocker {
        if card == pending {
            view.selected_moves.retain(|number| {
                !blocker_moves
                    .iter()
                    .any(|candidate| candidate.number == *number && candidate.card == Some(pending))
            });
            view.pending_blocker = None;
            return;
        }
        let pair = blocker_moves.iter().find(|candidate| {
            candidate.card == Some(pending)
                && matches!(candidate.kind, MoveKind::Blocker { blocks: Some(blocked) } if blocked == card)
        });
        if let Some(pair) = pair {
            view.toggle_selected(pair.number);
            view.pending_blocker = None;
            return;
        }
    }
    if blocker_moves.iter().any(|candidate| candidate.card == Some(card)) {
        let already: Vec<u32> = view
            .selected_moves
            .iter()
            .copied()
            .filter(|number| {
                blocker_moves
                    .iter()
                    .any(|candidate| candidate.number == *number && candidate.card == Some(card))
            })
            .collect();
        if !already.is_empty() {
            for number in &already {
                view.toggle_selected(*number);
            }
            return;
        }
        view.pending_blocker = Some(card);
    }
}

// no test_usage necessary
