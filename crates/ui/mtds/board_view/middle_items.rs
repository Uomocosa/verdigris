use verdigris_server::{MoveKind, NumberedMove};

use crate::views::{ClickPlace, Clickable};
use crate::{BoardLayout, BoardView, View};

pub fn middle_items(board: &View, layout: &BoardLayout, drawn_cards: &[u64]) -> Vec<Clickable> {
    let middle: Vec<&NumberedMove> = board
        .moves
        .iter()
        .filter(|candidate| {
            matches!(candidate.kind, MoveKind::Mode | MoveKind::Number)
                || (board.question.is_some()
                    && candidate.kind == MoveKind::Target
                    && candidate.target_player.is_none()
                    && candidate.target_stack.is_none()
                    && candidate.card.is_none_or(|card| !drawn_cards.contains(&card)))
        })
        .collect();
    let texts: Vec<String> = middle.iter().map(|candidate| candidate.text.clone()).collect();
    let rects = BoardView::middle_list_rects(layout, &texts);
    middle
        .iter()
        .zip(rects)
        .map(|(candidate, rect)| Clickable {
            name: candidate.text.clone(),
            place: ClickPlace::List,
            card: candidate.card,
            rect,
            move_number: Some(candidate.number),
        })
        .collect()
}

// no test_usage necessary
