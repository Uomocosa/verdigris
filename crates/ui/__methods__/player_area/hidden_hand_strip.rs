use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px, rgb};

use crate::CardVisibility;
use crate::views::{
    CARD_BORDER, CARD_CORNER_RATIO, CardFace, CardView, CountStack, HIDDEN_HAND_CARD_HEIGHT,
    HIDDEN_HAND_STRIDE, HandFan, PlayerArea,
};

pub fn hidden_hand_strip(area: &PlayerArea) -> AnyElement {
    let card_width = HIDDEN_HAND_CARD_HEIGHT * 63.0 / 88.0;
    let shown: Vec<_> =
        area.hand.iter().filter(|card| card.visibility != CardVisibility::Hidden).collect();
    let followers = HandFan::scalar_count(shown.len().saturating_sub(1));
    let strip_width = HIDDEN_HAND_STRIDE.mul_add(followers, card_width);
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .child(div().text_sm().child(format!("Hand ({})", area.hand.len())))
        .child(
            div().relative().w(px(strip_width)).h(px(HIDDEN_HAND_CARD_HEIGHT)).children(
                shown.iter().enumerate().map(|(index, card)| {
                    let left = HIDDEN_HAND_STRIDE * HandFan::scalar_count(index);
                    match card.visibility {
                        CardVisibility::Front => div()
                            .absolute()
                            .left(px(left))
                            .top(px(0.0))
                            .child(CardView {
                                card: (*card).clone(),
                                face: CardFace::Full,
                                on_click: None,
                            })
                            .into_any_element(),
                        CardVisibility::Back => div()
                            .absolute()
                            .left(px(left))
                            .top(px(0.0))
                            .w(px(card_width))
                            .h(px(HIDDEN_HAND_CARD_HEIGHT))
                            .rounded(px(card_width * CARD_CORNER_RATIO))
                            .overflow_hidden()
                            .border(px(1.0))
                            .border_color(rgb(CARD_BORDER))
                            .child(CountStack::back_layer(card_width * CARD_CORNER_RATIO))
                            .into_any_element(),
                        CardVisibility::Hidden => div().into_any_element(),
                    }
                }),
            ),
        )
        .into_any_element()
}

// no test_usage necessary
