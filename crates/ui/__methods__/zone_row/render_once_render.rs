use gpui::{App, IntoElement, ParentElement, Styled, Window, div, px};

use crate::views;

pub fn render_once_render(
    view: views::ZoneRow,
    _window: &mut Window,
    _cx: &mut App,
) -> impl IntoElement {
    let cards = view.cards;
    let tiles = if cards.is_empty() {
        div().text_xs().child("empty")
    } else {
        div().flex().flex_row().flex_wrap().gap_2().children(cards.into_iter().map(|card| {
            views::CardView {
                card,
                on_click: None,
            }
        }))
    };
    div().flex().flex_col().gap(px(4.0)).child(div().text_sm().child(view.label)).child(tiles)
}

// no test_usage necessary
