use gpui::{
    AnimationExt, AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    SpringAnimation, SpringConfig, StatefulInteractiveElement as _, Styled, div, px,
};

use crate::CardSnapshot;
use crate::CardVisibility;
use crate::cards;
use crate::views::{
    self, CARD_ASPECT, CardFace, CardView, HAND_CARD_HEIGHT, HAND_FAN_HOVER_LIFT,
    HAND_FAN_HOVER_SCALE,
};

const FAN_SPRING: SpringConfig = SpringConfig::new(256.0, 32.0, 1.0);

pub fn fan_card(
    view: &views::HandFan,
    cx: &Context<views::HandFan>,
    card: &CardSnapshot,
    fan_index: usize,
    page_visible: usize,
    hovered_slot: Option<usize>,
    on_click: Option<views::ClickHandler>,
) -> AnyElement {
    let stride = views::HandFan::stride(page_visible, view.fan_width);
    let card_width = HAND_CARD_HEIGHT * CARD_ASPECT;
    let gaps = views::HandFan::scalar_count(page_visible.saturating_sub(1));
    let fan_origin = (view.fan_width - stride.mul_add(gaps, card_width)) * 0.5;
    let spawn = views::HandFan::scalar_count(page_visible);
    let bits = card.entity.to_bits();
    let slot = views::HandFan::scalar_count(fan_index);
    let is_hovered = view.hovered == Some(card.entity);
    let lift = f32::from(is_hovered) * HAND_FAN_HOVER_LIFT;
    let scale = f32::from(is_hovered).mul_add(HAND_FAN_HOVER_SCALE - 1.0, 1.0);
    let spread = views::HandFan::spread_for(fan_index, hovered_slot);
    let is_front = card.visibility == CardVisibility::Front;
    let brightness = if card.is_playable() { 1.0 } else { 0.85 };
    let entering = view.entering.contains(&card.entity);
    let fade_from = f32::from(!entering);
    let spawn_from = if entering { spawn } else { slot };
    let entity = card.entity;
    let report = view.on_hover.clone();
    let scale_card = card.clone();
    let positioned_card = div()
        .with_spring(
            ("hand-fan-spread", bits),
            SpringAnimation::new(FAN_SPRING).to(spread).from(0.0),
            |element, spread| element.ml(px(spread)),
        )
        .child(
            div()
                .with_spring(
                    ("hand-fan-lift", bits),
                    SpringAnimation::new(FAN_SPRING).to(lift).from(lift),
                    |element, lift| element.mt(px(-lift)),
                )
                .child(
                    div()
                        .with_spring(
                            ("hand-fan-fade", bits),
                            SpringAnimation::new(FAN_SPRING).to(1.0).from(fade_from),
                            move |element, fade| element.opacity(fade * brightness),
                        )
                        .child(div().with_spring(
                            ("hand-fan-scale", bits),
                            SpringAnimation::new(FAN_SPRING).to(scale).from(1.0),
                            move |element, scale| {
                                let child = if is_front {
                                    cards::HandCard {
                                        card: scale_card.clone(),
                                        mana_symbols: scale_card.mana_cost(),
                                        width: HAND_CARD_HEIGHT * CARD_ASPECT * scale,
                                        on_click: on_click.clone(),
                                    }
                                    .into_any_element()
                                } else {
                                    CardView {
                                        card: scale_card.clone(),
                                        face: CardFace::Back,
                                        on_click: on_click.clone(),
                                    }
                                    .into_any_element()
                                };
                                element.child(child)
                            },
                        )),
                ),
        );
    div()
        .absolute()
        .id(("hand-fan-card", bits))
        .on_hover(cx.listener(
            move |fan: &mut views::HandFan, hovered: &bool, window, cx| {
                fan.hovered = if *hovered {
                    Some(entity)
                } else if fan.hovered == Some(entity) {
                    None
                } else {
                    fan.hovered
                };
                if let Some(report) = report.as_ref() {
                    report(&fan.hovered, window, cx);
                }
                cx.notify();
            },
        ))
        .with_spring(
            ("hand-fan-slot", bits),
            SpringAnimation::new(FAN_SPRING).to(slot).from(spawn_from),
            move |placed, slot| {
                placed
                    .left(px(stride.mul_add(slot, fan_origin)))
                    .top(px(views::HandFan::rise_at(slot, page_visible)))
            },
        )
        .child(positioned_card)
        .into_any_element()
}

// no test_usage necessary
