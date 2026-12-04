use gpui::{App, IntoElement, ParentElement, Styled, Window, div, px, rgba};

use crate::cards;
use crate::views;

pub fn render_once_render(
    view: cards::InspectCard,
    _window: &mut Window,
    _cx: &mut App,
) -> impl IntoElement {
    let cards::InspectCard { card, width } = view;
    div()
        .rounded(px(12.0))
        .border_2()
        .border_color(rgba(views::SELECTED_GLOW))
        .child(cards::HandCard {
            mana_symbols: card.mana_cost(),
            card,
            width,
            on_click: None,
        })
        .into_any_element()
}

// no test_usage necessary
