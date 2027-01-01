use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px, rgb};

use crate::BoardView;
use crate::online;
use crate::views;

pub fn online_start_panel(
    snapshot: &views::OnlineSnapshot,
    width: f32,
    height: f32,
) -> (AnyElement, Vec<online::PageElement>) {
    let layout = BoardView::online_start_layout(snapshot, width, height);
    let elements = BoardView::online_start_elements(snapshot, &layout);
    let root = div()
        .absolute()
        .inset_0()
        .child(
            div()
                .absolute()
                .left(px(0.0))
                .top(px(layout.top))
                .w(px(width))
                .h(px(layout.heading_height))
                .flex()
                .items_center()
                .justify_center()
                .font_family("Cinzel")
                .font_weight(FontWeight::BOLD)
                .text_size(px(if layout.portrait { 36.0 } else { 52.0 }))
                .text_color(rgb(views::CREAM_TEXT))
                .child("VERDIGRIS"),
        )
        .child(BoardView::online_new_game_panel(snapshot, &layout))
        .child(BoardView::online_games_panel(snapshot, &layout))
        .into_any_element();
    (root, elements)
}

// no test_usage necessary
