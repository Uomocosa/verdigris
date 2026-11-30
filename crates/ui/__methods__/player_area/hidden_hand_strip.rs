use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px, rgb};

use crate::views::{
    CARD_BORDER, CARD_CORNER_RATIO, CountStack, HIDDEN_HAND_CARD_HEIGHT, HIDDEN_HAND_STRIDE,
    HandFan, PlayerArea,
};

pub fn hidden_hand_strip(area: &PlayerArea) -> AnyElement {
    let card_width = HIDDEN_HAND_CARD_HEIGHT * 63.0 / 88.0;
    let count = area.hand.len();
    let followers = HandFan::scalar_count(count.saturating_sub(1));
    let strip_width = HIDDEN_HAND_STRIDE.mul_add(followers, card_width);
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .child(div().text_sm().child(format!("Hand ({count})")))
        .child(
            div().relative().w(px(strip_width)).h(px(HIDDEN_HAND_CARD_HEIGHT)).children(
                (0..count).map(|index| {
                    let left = HIDDEN_HAND_STRIDE * HandFan::scalar_count(index);
                    div()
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
                }),
            ),
        )
        .into_any_element()
}

// no test_usage necessary
