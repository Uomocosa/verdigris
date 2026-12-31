use verdigris_server::CardVisibility;

use crate::views::{ClickPlace, Clickable};
use crate::{BoardLayout, BoardView, CardView, View};

pub fn hand_items(board: &View, layout: &BoardLayout) -> Vec<Clickable> {
    let mut items: Vec<Clickable> = Vec::new();
    if let Some(mine) = board.players.first() {
        let shown: Vec<&CardView> =
            mine.hand.iter().filter(|card| card.visibility != CardVisibility::Hidden).collect();
        for (index, card) in shown.iter().enumerate() {
            items.push(Clickable {
                name: card.name().to_owned(),
                place: ClickPlace::Hand,
                card: Some(card.id),
                rect: layout.hand_card_rect(index, shown.len()),
                move_number: BoardView::first_move_for_card(board, card.id),
            });
        }
    }
    items
}

// no test_usage necessary
