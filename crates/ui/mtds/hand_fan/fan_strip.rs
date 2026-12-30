use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Context, IntoElement, ParentElement as _, Styled, Window, div, px,
};
use verdigris_rule_engine::HAND;

use crate::CardVisibility;
use crate::views::{self, CARD_ASPECT, CardClickTarget, ClickHandler, HAND_CARD_HEIGHT};

pub fn fan_strip(
    view: &views::HandFan,
    cx: &Context<views::HandFan>,
    scale_factor: f32,
    renderer: &gpui::SvgRenderer,
) -> AnyElement {
    let shown: Vec<_> =
        view.cards.iter().filter(|card| card.visibility != CardVisibility::Hidden).collect();
    let total = shown.len();
    let visible = view.page_visible_count(total);
    let range = view.page_range(view.offset, total);
    let card_width = HAND_CARD_HEIGHT * CARD_ASPECT * view.scale;
    let stride = views::HandFan::stride(visible, view.scale);
    let gaps = views::HandFan::scalar_count(visible.saturating_sub(1));
    let edge_drop = views::HandFan::rise_at(gaps, visible, view.scale);
    let strip = div()
        .relative()
        .w(px(stride.mul_add(gaps, card_width)))
        .h(px(HAND_CARD_HEIGHT.mul_add(view.scale, edge_drop)));
    if total == 0 {
        return strip.into_any_element();
    }
    let mut positioned: Vec<_> = shown.iter().skip(range.start).take(visible).enumerate().collect();
    positioned.sort_by_key(|(_, card)| view.hovered == Some(card.entity));
    let hovered_slot = positioned
        .iter()
        .find(|(_, card)| view.hovered == Some(card.entity))
        .map(|(slot, _)| *slot);
    strip
        .children(positioned.into_iter().map(|(fan_index, &card)| {
            let on_click = view.on_card_click.as_ref().map(|resolver| {
                let resolver = Rc::clone(resolver);
                let target = CardClickTarget {
                    card: card.clone(),
                    player: view.player,
                    zone: *HAND,
                };
                let handler: ClickHandler = Rc::new(
                    move |_event: &ClickEvent, window: &mut Window, app: &mut App| {
                        resolver(&target, window, app);
                    },
                );
                handler
            });
            view.fan_card(
                cx,
                card,
                fan_index,
                visible,
                hovered_slot,
                on_click,
                scale_factor,
                renderer.clone(),
            )
        }))
        .into_any_element()
}

// no test_usage necessary
