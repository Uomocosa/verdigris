use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px, rgb, rgba};

use crate::BoardView;
use crate::layout;
use crate::online;
use crate::views;

pub fn online_closed_panel(
    snapshot: &views::OnlineSnapshot,
    width: f32,
    height: f32,
) -> (AnyElement, Vec<online::PageElement>) {
    let portrait = width < 600.0;
    let (pad_x, pad_y) = if portrait { (18.0, 18.0) } else { (30.0, 28.0) };
    let panel_w = if portrait { width - 32.0 } else { 480.0 };
    let inner_w = 2.0_f32.mul_add(-pad_x, panel_w);
    let text_h = if portrait { 40.0 } else { 20.0 };
    let panel_h = pad_y + 28.0 + 14.0 + text_h + 20.0 + 50.0 + pad_y;
    let panel_x = (width - panel_w) / 2.0;
    let panel_y = ((height - panel_h) / 2.0).max(8.0);
    let back_y = panel_y + pad_y + 28.0 + 14.0 + text_h + 20.0;
    let elements = vec![BoardView::online_element(
        "Back to the start page",
        "back",
        layout::Rect {
            x: panel_x + pad_x,
            y: back_y,
            width: inner_w,
            height: 50.0,
        },
        None,
        None,
        None,
    )];
    let panel = BoardView::online_panel(layout::Rect {
        x: panel_x,
        y: panel_y,
        width: panel_w,
        height: panel_h,
    })
    .flex()
    .flex_col()
    .px(px(pad_x))
    .py(px(pad_y))
    .child(
        div()
            .h(px(28.0))
            .flex()
            .items_center()
            .justify_center()
            .font_family("Alegreya")
            .font_weight(FontWeight::EXTRA_BOLD)
            .text_size(px(24.0))
            .text_color(rgb(views::CREAM_TEXT))
            .child("Game closed"),
    )
    .child(BoardView::online_spacer(14.0))
    .child(
        div()
            .h(px(text_h))
            .flex()
            .items_center()
            .justify_center()
            .text_center()
            .font_family("Inter")
            .text_size(px(14.0))
            .text_color(rgba(views::TEXT_LEGAL))
            .child(snapshot.closed_text.clone().unwrap_or_default()),
    )
    .child(BoardView::online_spacer(20.0))
    .child(BoardView::online_primary_button("Back to the start page"));
    let root = div().absolute().inset_0().child(panel).into_any_element();
    (root, elements)
}

// no test_usage necessary
