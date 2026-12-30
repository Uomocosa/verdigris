use gpui::{App, InteractiveElement, IntoElement, ParentElement, Styled, Window, div, px, rgba};

use crate::constants;
use crate::views::{
    CARD_ASPECT, CountStack, GOLD_RIM_FAINT, HandFan, PILE_STACK_LARGE, PILE_STACK_MEDIUM,
    PILE_STACK_OFFSET, PILE_STACK_SMALL,
};

pub fn render_once_render(view: CountStack, window: &Window, _cx: &mut App) -> impl IntoElement {
    let scale_factor = window.scale_factor();
    let stack = view.clone();
    let CountStack {
        top, hidden_top, ..
    } = view;
    let card_width = stack.card_height * CARD_ASPECT;
    let corner_radius = card_width * constants::CARD_CORNER_RATIO;
    let underlayers = if stack.count <= 1 {
        0
    } else if stack.count <= 5 {
        PILE_STACK_SMALL
    } else if stack.count <= 15 {
        PILE_STACK_MEDIUM
    } else {
        PILE_STACK_LARGE
    };
    let layer_offset = PILE_STACK_OFFSET * stack.card_height / 90.0;
    let pad = layer_offset * HandFan::scalar_count(underlayers);
    let pile = match top {
        Some(card) => stack.top_card_pile(
            &card,
            card_width,
            corner_radius,
            pad,
            underlayers,
            scale_factor,
        ),
        None if stack.count > 0 => div()
            .w(px(card_width + pad))
            .h(px(stack.card_height + pad))
            .relative()
            .children((0..underlayers).map(|index| {
                let shift = layer_offset * HandFan::scalar_count(index);
                div()
                    .absolute()
                    .left(px(shift))
                    .top(px(shift))
                    .w(px(card_width))
                    .h(px(stack.card_height))
                    .rounded(px(corner_radius))
                    .overflow_hidden()
                    .child(CountStack::back_layer(
                        corner_radius,
                        card_width,
                        stack.card_height,
                        scale_factor,
                    ))
            }))
            .child(
                div()
                    .absolute()
                    .left(px(pad))
                    .top(px(pad))
                    .w(px(card_width))
                    .h(px(stack.card_height))
                    .rounded(px(corner_radius))
                    .overflow_hidden()
                    .child(CountStack::back_layer(
                        corner_radius,
                        card_width,
                        stack.card_height,
                        scale_factor,
                    )),
            )
            .child(stack.count_badge())
            .into_any_element(),
        None => div()
            .w(px(card_width))
            .h(px(stack.card_height))
            .rounded(px(corner_radius))
            .border_1()
            .border_dashed()
            .border_color(rgba(GOLD_RIM_FAINT))
            .into_any_element(),
    };
    let root = div().id(format!("pile-{}", stack.label)).child(pile);
    if hidden_top {
        div().opacity(0.0).child(root).into_any_element()
    } else {
        root.into_any_element()
    }
}

// no test_usage necessary
