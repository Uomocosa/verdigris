use gpui::{App, IntoElement, ParentElement, Styled, Window, div, px, rgb};

use crate::views::{
    CARD_ASPECT, CARD_BORDER, CARD_CORNER_RATIO, CardFace, CardView, CountStack, HandFan,
    PILE_STACK_LARGE, PILE_STACK_MEDIUM, PILE_STACK_OFFSET, PILE_STACK_SMALL,
};

pub fn render_once_render(
    view: CountStack,
    _window: &mut Window,
    _cx: &mut App,
) -> impl IntoElement {
    let card_width = view.card_height * CARD_ASPECT;
    let corner_radius = card_width * CARD_CORNER_RATIO;
    let underlayers = if view.count <= 1 {
        0
    } else if view.count <= 5 {
        PILE_STACK_SMALL
    } else if view.count <= 15 {
        PILE_STACK_MEDIUM
    } else {
        PILE_STACK_LARGE
    };
    let pad = PILE_STACK_OFFSET * HandFan::scalar_count(underlayers);
    let pile = match view.top.clone() {
        Some(card) => div()
            .w(px(card_width + pad))
            .h(px(view.card_height + pad))
            .relative()
            .children((0..underlayers).map(|index| {
                let shift = PILE_STACK_OFFSET * HandFan::scalar_count(index);
                div()
                    .absolute()
                    .left(px(shift))
                    .top(px(shift))
                    .w(px(card_width))
                    .h(px(view.card_height))
                    .rounded(px(corner_radius))
                    .overflow_hidden()
                    .child(CountStack::back_layer(corner_radius))
            }))
            .child(
                div()
                    .absolute()
                    .left(px(pad))
                    .top(px(pad))
                    .w(px(card_width))
                    .h(px(view.card_height))
                    .child(CardView {
                        card,
                        face: CardFace::Pile(view.card_height),
                        on_click: None,
                    }),
            )
            .child(view.count_badge())
            .into_any_element(),
        None if view.count > 0 => div()
            .w(px(card_width + pad))
            .h(px(view.card_height + pad))
            .relative()
            .children((0..underlayers).map(|index| {
                let shift = PILE_STACK_OFFSET * HandFan::scalar_count(index);
                div()
                    .absolute()
                    .left(px(shift))
                    .top(px(shift))
                    .w(px(card_width))
                    .h(px(view.card_height))
                    .rounded(px(corner_radius))
                    .overflow_hidden()
                    .child(CountStack::back_layer(corner_radius))
            }))
            .child(
                div()
                    .absolute()
                    .left(px(pad))
                    .top(px(pad))
                    .w(px(card_width))
                    .h(px(view.card_height))
                    .rounded(px(corner_radius))
                    .overflow_hidden()
                    .child(CountStack::back_layer(corner_radius)),
            )
            .child(view.count_badge())
            .into_any_element(),
        None => div()
            .w(px(card_width))
            .h(px(view.card_height))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(corner_radius))
            .border_1()
            .border_color(rgb(CARD_BORDER))
            .text_xs()
            .child(format!("{}", view.count))
            .into_any_element(),
    };
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(2.0))
        .child(pile)
        .child(div().text_xs().child(view.label))
}

// no test_usage necessary
