use gpui::{App, IntoElement, Window};

use crate::cards;

pub fn render_once_render(
    view: cards::StackCard,
    _window: &mut Window,
    _cx: &mut App,
) -> impl IntoElement {
    let cards::StackCard { card, width } = view;
    cards::HandCard {
        mana_symbols: card.mana_cost(),
        card,
        width,
        on_click: None,
    }
}

// no test_usage necessary
