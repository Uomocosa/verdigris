use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px, rgb, rgba};

use crate::BoardView;
use crate::layout;
use crate::views;

pub fn online_waiting_div(
    snapshot: &views::OnlineSnapshot,
    layout: &views::OnlineWaitingLayout,
) -> AnyElement {
    BoardView::online_panel(layout::Rect {
        x: layout.panel_x,
        y: layout.panel_y,
        width: layout.panel_w,
        height: layout.panel_h,
    })
    .flex()
    .flex_col()
    .items_center()
    .px(px(layout.pad_x))
    .py(px(layout.pad_y))
    .child(
        div()
            .h(px(16.0))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(12.0))
            .text_color(rgb(0x00d9_b56a))
            .child("\u{25c6}")
            .child("\u{25c6}")
            .child("\u{25c6}"),
    )
    .child(BoardView::online_spacer(16.0))
    .child(BoardView::online_centred(
        "Waiting for the other player",
        layout.heading_h,
        24.0,
        rgb(views::CREAM_TEXT).into(),
        true,
    ))
    .child(BoardView::online_spacer(8.0))
    .child(BoardView::online_centred(
        "Send this link. Whoever opens it joins your game.",
        layout.note_h,
        14.0,
        rgba(views::TEXT_LEGAL).into(),
        false,
    ))
    .child(BoardView::online_spacer(16.0))
    .child(
        div()
            .w_full()
            .h(px(40.0))
            .flex()
            .items_center()
            .rounded(px(8.0))
            .border(px(1.5))
            .border_color(rgba(views::TEXT_BORDER_BUTTON))
            .bg(rgba(0x0b0d_10aa))
            .px(px(12.0))
            .font_family("Inter")
            .text_size(px(13.0))
            .text_color(rgb(views::CREAM_TEXT))
            .child(div().w_full().truncate().child(snapshot.link.clone().unwrap_or_default())),
    )
    .child(BoardView::online_spacer(16.0))
    .child(BoardView::online_primary_button(&snapshot.copy_label))
    .child(BoardView::online_spacer(16.0))
    .child(BoardView::online_centred(
        &snapshot.waiting_line.clone().unwrap_or_default(),
        18.0,
        13.0,
        rgba(views::TEXT_SUBDUED).into(),
        false,
    ))
    .child(BoardView::online_spacer(16.0))
    .child(BoardView::online_quiet_button(
        "Back",
        layout.back_w,
        layout.back_h,
    ))
    .into_any_element()
}

// no test_usage necessary
