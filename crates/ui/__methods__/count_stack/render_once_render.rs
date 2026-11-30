use gpui::{App, IntoElement, ParentElement, Styled, Window, div, px, rgb};

use crate::views::{
    CARD_BACK_TINT, CARD_BORDER, CARD_CORNER_RATIO, CardFace, CardView, CountStack,
    PILE_CARD_HEIGHT, PILE_CARD_WIDTH,
};

const STACK_DEPTH: f32 = 4.0;

pub fn render_once_render(
    view: CountStack,
    _window: &mut Window,
    _cx: &mut App,
) -> impl IntoElement {
    let corner_radius = PILE_CARD_WIDTH * CARD_CORNER_RATIO;
    let pile = match view.top.clone() {
        Some(card) => div()
            .w(px(PILE_CARD_WIDTH))
            .h(px(PILE_CARD_HEIGHT))
            .relative()
            .child(CardView {
                card,
                face: CardFace::Pile,
                on_click: None,
            })
            .child(view.count_badge())
            .into_any_element(),
        None if view.count > 0 => div()
            .w(px(PILE_CARD_WIDTH + STACK_DEPTH))
            .h(px(PILE_CARD_HEIGHT + STACK_DEPTH))
            .relative()
            .child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(0.0))
                    .w(px(PILE_CARD_WIDTH))
                    .h(px(PILE_CARD_HEIGHT))
                    .rounded(px(corner_radius))
                    .bg(rgb(CARD_BACK_TINT)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(STACK_DEPTH))
                    .top(px(STACK_DEPTH))
                    .w(px(PILE_CARD_WIDTH))
                    .h(px(PILE_CARD_HEIGHT))
                    .rounded(px(corner_radius))
                    .bg(rgb(CARD_BACK_TINT)),
            )
            .child(view.count_badge())
            .into_any_element(),
        None => div()
            .w(px(PILE_CARD_WIDTH))
            .h(px(PILE_CARD_HEIGHT))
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
