use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, rgb, rgba};

use crate::constants::{TEXT, WIN_OVERLAY, WIN_TEXT};
use crate::{BoardSnapshot, BoardView};

pub fn win_overlay(board: &BoardSnapshot) -> Option<AnyElement> {
    let winner = board.winner?;
    Some(
        div()
            .absolute()
            .inset_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .bg(rgba(WIN_OVERLAY))
            .child(
                div()
                    .text_3xl()
                    .text_color(rgb(WIN_TEXT))
                    .child(format!("{} wins", BoardView::label_for(board, winner))),
            )
            .child(div().text_sm().text_color(rgb(TEXT)).child("New game to play again"))
            .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use crate::{BoardView, EngineHost};

    use super::win_overlay;

    #[test]
    fn test_usage() {
        let view = BoardView::from(EngineHost::new_two_player());
        assert!(win_overlay(&view.snapshot).is_none());
    }
}
