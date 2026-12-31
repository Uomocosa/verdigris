use crate::views::{ClickPlace, Clickable};
use crate::{BoardLayout, BoardView, View};

pub fn stack_items(board: &View, layout: &BoardLayout) -> Vec<Clickable> {
    board
        .stack
        .iter()
        .rev()
        .enumerate()
        .map(|(index, item)| Clickable {
            name: item.name.clone().unwrap_or_else(|| "Stack item".to_owned()),
            place: ClickPlace::Stack,
            card: item.card,
            rect: BoardView::stack_item_rect(layout, index),
            move_number: board
                .moves
                .iter()
                .find(|candidate| candidate.target_stack == Some(item.id))
                .map(|candidate| candidate.number),
        })
        .collect()
}

// no test_usage necessary
