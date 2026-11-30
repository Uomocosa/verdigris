use std::rc::Rc;

use gpui::{
    AnimationExt, AnyElement, App, ClickEvent, Context, InteractiveElement as _, IntoElement,
    ParentElement as _, SpringAnimation, SpringConfig, StatefulInteractiveElement as _, Styled,
    Window, div, px,
};
use verdigris_rule_engine::HAND;

use crate::CardVisibility;
use crate::views::{
    self, CARD_ASPECT, CardClickTarget, CardFace, CardView, ClickHandler, HAND_CARD_HEIGHT,
    HAND_FAN_EDGE_DROP, HAND_FAN_HOVER_LIFT, HAND_FAN_WIDTH,
};

const FAN_SPRING: SpringConfig = SpringConfig::new(256.0, 32.0, 1.0);

pub fn fan_strip(view: &views::HandFan, cx: &Context<views::HandFan>) -> AnyElement {
    let shown: Vec<_> =
        view.cards.iter().filter(|card| card.visibility != CardVisibility::Hidden).collect();
    let total = shown.len();
    let visible = views::HandFan::visible_count(total);
    let range = views::HandFan::visible_range(view.offset, total);
    let stride = views::HandFan::stride(visible);
    let card_width = HAND_CARD_HEIGHT * CARD_ASPECT;
    let gaps = views::HandFan::scalar_count(visible.saturating_sub(1));
    let fan_origin = (HAND_FAN_WIDTH - stride.mul_add(gaps, card_width)) * 0.5;
    let spawn = views::HandFan::scalar_count(visible);
    let strip = div().relative().w(px(HAND_FAN_WIDTH)).h(px(HAND_CARD_HEIGHT + HAND_FAN_EDGE_DROP));
    if total == 0 {
        return strip.child(div().text_xs().child("empty")).into_any_element();
    }
    let mut positioned: Vec<_> = shown.iter().skip(range.start).take(visible).enumerate().collect();
    positioned.sort_by_key(|(_, card)| view.hovered == Some(card.entity));
    strip
        .children(positioned.into_iter().map(|(fan_index, &card)| {
            let bits = card.entity.to_bits();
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
            let slot = views::HandFan::scalar_count(fan_index);
            let lift = f32::from(view.hovered == Some(card.entity)) * HAND_FAN_HOVER_LIFT;
            let fade_from = if view.entering.contains(&card.entity) {
                0.0
            } else {
                1.0
            };
            let spawn_from = if view.entering.contains(&card.entity) {
                spawn
            } else {
                slot
            };
            let entity = card.entity;
            div()
                .absolute()
                .id(("hand-fan-card", bits))
                .on_hover(
                    cx.listener(move |fan: &mut views::HandFan, hovered: &bool, _, cx| {
                        fan.hovered = hovered.then_some(entity);
                        cx.notify();
                    }),
                )
                .with_spring(
                    ("hand-fan-slot", bits),
                    SpringAnimation::new(FAN_SPRING).to(slot).from(spawn_from),
                    move |placed, slot| {
                        placed
                            .left(px(stride.mul_add(slot, fan_origin)))
                            .top(px(views::HandFan::rise_at(slot, visible)))
                    },
                )
                .child(
                    div()
                        .with_spring(
                            ("hand-fan-lift", bits),
                            SpringAnimation::new(FAN_SPRING).to(lift).from(lift),
                            move |lifted, lift| lifted.mt(px(-lift)),
                        )
                        .child(
                            div()
                                .with_spring(
                                    ("hand-fan-fade", bits),
                                    SpringAnimation::new(FAN_SPRING).to(1.0).from(fade_from),
                                    gpui::Styled::opacity,
                                )
                                .child(CardView {
                                    card: card.clone(),
                                    face: match card.visibility {
                                        CardVisibility::Front => CardFace::Full,
                                        CardVisibility::Back | CardVisibility::Hidden => {
                                            CardFace::Back
                                        }
                                    },
                                    on_click,
                                }),
                        ),
                )
        }))
        .into_any_element()
}

// no test_usage necessary
