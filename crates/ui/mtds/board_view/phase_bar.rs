use gpui::{IntoElement, ParentElement, Styled, div, px, rgb};

use crate::BoardView;
use crate::constants::{CHOICE_TEXT, HEADER_BACKGROUND};
use crate::{BoardSnapshot, views};

pub fn phase_bar(
    board: &BoardSnapshot,
    toast: Option<String>,
    action_bar: views::ActionBar,
) -> gpui::AnyElement {
    div()
        .flex()
        .flex_row()
        .flex_wrap()
        .flex_shrink_0()
        .justify_between()
        .items_center()
        .rounded(px(6.0))
        .bg(rgb(HEADER_BACKGROUND))
        .px_3()
        .py_1()
        .text_sm()
        .child(format!("Turn {} — {:?}", board.turn_number, board.step))
        .child(format!(
            "Active: {}",
            BoardView::label_for(board, board.active_player)
        ))
        .child(format!(
            "Priority: {}",
            board.priority_player.map_or_else(
                || "none".to_owned(),
                |entity| BoardView::label_for(board, entity)
            )
        ))
        .child(div().text_sm().child(toast.unwrap_or_default()))
        .child(
            div()
                .text_sm()
                .text_color(rgb(CHOICE_TEXT))
                .child(BoardView::choice_label(board).unwrap_or_default()),
        )
        .child(action_bar)
        .into_any_element()
}

// no test_usage necessary
