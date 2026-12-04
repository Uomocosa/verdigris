use gpui::{IntoElement, ParentElement, Styled, div, px, rgb, rgba};

use crate::BoardView;
use crate::constants;
use crate::layout;
use crate::views::{ACTIONABLE_GLOW, GOLD_RIM, MUTED_TEXT, PLATE_BACKGROUND};
use crate::{BoardSnapshot, views};

pub fn phase_bar(
    board: &BoardSnapshot,
    toast: Option<String>,
    action_bar: views::ActionBar,
    orientation: layout::Orientation,
    viewport_height: f32,
) -> Vec<gpui::AnyElement> {
    let prompt = BoardView::choice_label(board).unwrap_or_default();
    let notice = toast.unwrap_or_default();
    let status = if prompt.is_empty() {
        div().into_any_element()
    } else {
        div()
            .w(px(420.0))
            .text_right()
            .text_sm()
            .text_color(rgb(constants::CHOICE_TEXT))
            .child(prompt)
            .into_any_element()
    };
    let toast_line = if notice.is_empty() {
        div().into_any_element()
    } else {
        div()
            .w(px(420.0))
            .text_right()
            .text_sm()
            .text_color(rgb(MUTED_TEXT))
            .child(notice)
            .into_any_element()
    };
    let dot = if board.priority_player.is_some() {
        div().w(px(6.0)).h(px(6.0)).rounded(px(3.0)).bg(rgba(ACTIONABLE_GLOW)).into_any_element()
    } else {
        div().into_any_element()
    };
    let plate = div()
        .rounded(px(10.0))
        .bg(rgba(PLATE_BACKGROUND))
        .border_1()
        .border_color(rgba(GOLD_RIM))
        .px_3()
        .py_1()
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .text_sm()
        .text_color(rgb(MUTED_TEXT))
        .child(format!(
            "Turn {} · {}",
            board.turn_number,
            BoardView::step_label(board.step)
        ))
        .child(dot);
    let seam_plate = div()
        .absolute()
        .left(px(16.0))
        .top(px(0.0))
        .h(px(viewport_height))
        .flex()
        .flex_col()
        .justify_center()
        .child(plate)
        .into_any_element();
    let status_bar = div()
        .absolute()
        .bottom(if orientation == layout::Orientation::Portrait {
            px(200.0)
        } else {
            px(8.0)
        })
        .right(px(8.0))
        .flex()
        .flex_col()
        .items_end()
        .gap(px(6.0))
        .child(status)
        .child(toast_line)
        .child(action_bar)
        .into_any_element();
    vec![seam_plate, status_bar]
}

// no test_usage necessary
