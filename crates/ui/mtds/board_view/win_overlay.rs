use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px, rgb, rgba};

use crate::constants::{TEXT, WIN_OVERLAY, WIN_TEXT};
use crate::views::{GOLD_RIM, PLATE_BACKGROUND};
use crate::{BoardView, View};

pub fn win_overlay(board: &View) -> Option<AnyElement> {
    let winner = board.winner_seat?;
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
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(8.0))
                    .rounded(px(14.0))
                    .bg(rgba(PLATE_BACKGROUND))
                    .border_1()
                    .border_color(rgba(GOLD_RIM))
                    .px(px(28.0))
                    .py(px(18.0))
                    .child(
                        div()
                            .text_3xl()
                            .text_color(rgb(WIN_TEXT))
                            .child(format!("{} wins", BoardView::label_for(board, winner))),
                    )
                    .child(div().text_sm().text_color(rgb(TEXT)).child("New game to play again")),
            )
            .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use crate::{BoardView, EngineHost};

    use super::win_overlay;

    #[test]
    fn test_usage() {
        let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        assert!(win_overlay(&view.view).is_none());
    }
}
