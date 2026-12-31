use crate::layout;
use crate::views::{ClickPlace, Clickable};
use crate::{BoardLayout, BoardView, View};

pub fn battlefield_items(
    board: &View,
    layout: &BoardLayout,
    selected_moves: &[u32],
) -> Vec<Clickable> {
    let mut items: Vec<Clickable> = Vec::new();
    let lifted: Vec<u64> = BoardView::lifted_cards(board, selected_moves);
    for (seat, player) in board.players.iter().enumerate() {
        let is_opponent = seat == 1;
        for (card, rect) in
            BoardView::battlefield_rects(board, layout, player, is_opponent, &lifted)
        {
            items.push(Clickable {
                name: card.name().to_owned(),
                place: ClickPlace::Battlefield,
                card: Some(card.id),
                rect,
                move_number: BoardView::first_move_for_card(board, card.id),
            });
        }
        if let Some(commander) = player.command_zone.first() {
            let pile = layout.pile_rect(is_opponent, false);
            let rect = if is_opponent {
                layout::Rect {
                    x: (-16.0_f32).mul_add(layout.scale, pile.x - pile.width),
                    y: pile.y,
                    width: pile.width,
                    height: pile.height,
                }
            } else {
                layout::Rect {
                    x: pile.x,
                    y: (-16.0_f32).mul_add(layout.scale, pile.y - pile.height),
                    width: pile.width,
                    height: pile.height,
                }
            };
            items.push(Clickable {
                name: commander.name().to_owned(),
                place: ClickPlace::CommandZone,
                card: Some(commander.id),
                rect,
                move_number: BoardView::first_move_for_card(board, commander.id),
            });
        }
    }
    items
}

// no test_usage necessary
