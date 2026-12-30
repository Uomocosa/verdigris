use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px, rgb};

use crate::CardVisibility;
use crate::cards;
use crate::layout;
use crate::views::{CARD_BORDER, CARD_CORNER_RATIO, CountStack, PlayerArea};

pub fn hidden_hand_strip(area: &PlayerArea) -> AnyElement {
    let layout = &area.layout;
    let shown: Vec<_> =
        area.hand.iter().filter(|card| card.visibility != CardVisibility::Hidden).collect();
    let count = shown.len();
    if count == 0 {
        return div()
            .relative()
            .w(px(layout::OPPONENT_HAND_CARD_WIDTH * layout.scale))
            .h(px(layout::OPPONENT_HAND_CARD_HEIGHT * layout.scale))
            .into_any_element();
    }
    let first = layout.opponent_hand_card_rect(0, count);
    let last = layout.opponent_hand_card_rect(count.saturating_sub(1), count);
    let strip_width = last.x + last.width - first.x;
    let card_width = layout::OPPONENT_HAND_CARD_WIDTH * layout.scale;
    let card_height = layout::OPPONENT_HAND_CARD_HEIGHT * layout.scale;
    div()
        .relative()
        .w(px(strip_width))
        .h(px(card_height))
        .children(shown.iter().enumerate().map(|(index, card)| {
            let rect = layout.opponent_hand_card_rect(index, count);
            let left = rect.x - first.x;
            match card.visibility {
                CardVisibility::Front => div()
                    .absolute()
                    .left(px(left))
                    .top(px(0.0))
                    .child(cards::HandCard {
                        card: (*card).clone(),
                        width: card_width,
                        on_click: None,
                    })
                    .into_any_element(),
                CardVisibility::Back => div()
                    .absolute()
                    .left(px(left))
                    .top(px(0.0))
                    .w(px(card_width))
                    .h(px(card_height))
                    .rounded(px(card_width * CARD_CORNER_RATIO))
                    .overflow_hidden()
                    .border(px(1.0))
                    .border_color(rgb(CARD_BORDER))
                    .child(CountStack::back_layer(card_width * CARD_CORNER_RATIO))
                    .into_any_element(),
                CardVisibility::Hidden => div().into_any_element(),
            }
        }))
        .into_any_element()
}

// no test_usage necessary
