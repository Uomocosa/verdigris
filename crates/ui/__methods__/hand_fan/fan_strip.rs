use std::rc::Rc;

use gpui::{AnyElement, App, ClickEvent, IntoElement, ParentElement, Styled, Window, div, px};
use verdigris_rule_engine::HAND;

use crate::views::{
    self, CARD_ASPECT, CardClickTarget, CardFace, CardView, ClickHandler, HAND_CARD_HEIGHT,
    HAND_FAN_EDGE_DROP, HAND_FAN_WIDTH,
};

pub fn fan_strip(view: &views::HandFan) -> AnyElement {
    let total = view.cards.len();
    let visible = views::HandFan::visible_count(total);
    let range = views::HandFan::visible_range(view.offset, total);
    let stride = views::HandFan::stride(visible);
    let card_width = HAND_CARD_HEIGHT * CARD_ASPECT;
    let gaps = views::HandFan::scalar_count(visible.saturating_sub(1));
    let fan_origin = (HAND_FAN_WIDTH - stride.mul_add(gaps, card_width)) * 0.5;
    let strip = div().relative().w(px(HAND_FAN_WIDTH)).h(px(HAND_CARD_HEIGHT + HAND_FAN_EDGE_DROP));
    if total == 0 {
        return strip.child(div().text_xs().child("empty")).into_any_element();
    }
    strip
        .children(
            view.cards.iter().skip(range.start).take(visible).enumerate().map(
                |(fan_index, card)| {
                    let on_click = view.on_card_click.as_ref().map(|resolver| {
                        let resolver = Rc::clone(resolver);
                        let target = CardClickTarget {
                            card: card.clone(),
                            player: view.player,
                            zone: HAND,
                        };
                        let handler: ClickHandler = Box::new(
                            move |_event: &ClickEvent, window: &mut Window, app: &mut App| {
                                resolver(&target, window, app);
                            },
                        );
                        handler
                    });
                    let left = stride.mul_add(views::HandFan::scalar_count(fan_index), fan_origin);
                    div()
                        .absolute()
                        .left(px(left))
                        .top(px(views::HandFan::rise(fan_index, visible)))
                        .child(CardView {
                            card: card.clone(),
                            face: CardFace::Full,
                            on_click,
                        })
                },
            ),
        )
        .into_any_element()
}

// no test_usage necessary
