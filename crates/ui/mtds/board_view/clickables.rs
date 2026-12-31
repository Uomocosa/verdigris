use crate::views;
use crate::{BoardLayout, BoardView, View};

pub fn clickables(
    board: &View,
    layout: &BoardLayout,
    menu_card: Option<u64>,
    selected_moves: &[u32],
    concede_armed: bool,
    amounts: &[(u32, u32)],
) -> Vec<views::Clickable> {
    let mut items: Vec<views::Clickable> = Vec::new();
    items.extend(BoardView::hand_items(board, layout));
    items.extend(BoardView::battlefield_items(board, layout, selected_moves));
    items.extend(BoardView::stack_items(board, layout));
    items.extend(BoardView::portrait_items(board, layout));
    items.extend(BoardView::button_items(
        board,
        layout,
        selected_moves,
        concede_armed,
        amounts,
    ));
    items.extend(BoardView::menu_items(board, layout, menu_card, &items));
    let drawn_cards: Vec<u64> = items.iter().filter_map(|item| item.card).collect();
    items.extend(BoardView::middle_items(board, layout, &drawn_cards));
    items.extend(BoardView::damage_items(board, layout, &items));
    items
}

#[cfg(test)]
mod tests {
    use crate::views;
    use verdigris_server::MoveKind;

    use super::clickables;
    use crate::{BoardLayout, BoardView, EngineHost};

    #[test]
    fn test_usage() {
        let board = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let items = clickables(&board.view, &layout, None, &[], false, &[]);
        assert!(
            items.iter().any(|item| item.name == "Pass" && item.place == views::ClickPlace::Button)
        );
        assert!(
            items.iter().any(|item| item.place == views::ClickPlace::Hand && item.card.is_some())
        );
        assert!(
            items
                .iter()
                .any(|item| item.name == "Opponent" && item.place == views::ClickPlace::Portrait)
        );
        let _ = MoveKind::Pass;
    }
}
