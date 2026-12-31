use verdigris_server::NumberedMove;

use crate::layout;
use crate::views;
use crate::{BoardLayout, View};

pub fn damage_receiver_rect(
    board: &View,
    layout: &BoardLayout,
    candidate: &NumberedMove,
    items: &[views::Clickable],
) -> Option<layout::Rect> {
    if let Some(seat) = candidate.damage_receiver_player {
        return Some(layout.avatar_rect(seat == 1));
    }
    let card = candidate.damage_receiver_card?;
    let _ = board;
    let _ = layout;
    items.iter().find(|item| item.card == Some(card)).map(|item| item.rect)
}

// no test_usage necessary
