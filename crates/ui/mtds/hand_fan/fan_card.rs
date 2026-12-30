use gpui::{
    AnimationExt, AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    SpringAnimation, SpringConfig, StatefulInteractiveElement as _, Styled, div, px,
};

use crate::CardSnapshot;
use crate::cards;
use crate::views;

const FAN_SPRING: SpringConfig = SpringConfig::new(256.0, 32.0, 1.0);

pub fn fan_card(
    view: &views::HandFan,
    cx: &Context<views::HandFan>,
    card: &CardSnapshot,
    fan_index: usize,
    visible: usize,
    hovered_slot: Option<usize>,
    on_click: Option<views::ClickHandler>,
    scale_factor: f32,
    renderer: gpui::SvgRenderer,
) -> AnyElement {
    let stride = views::HandFan::stride(visible, view.scale);
    let fan_scale = view.scale;
    let hover_scale = view.hover_scale;
    let card_height_design = view.card_height_design;
    let fan_origin = 0.0;
    let spawn = views::HandFan::scalar_count(visible);
    let bits = card.entity.to_bits();
    let slot = views::HandFan::scalar_count(fan_index);
    let is_hovered = view.hovered == Some(card.entity);
    let rise = views::HandFan::rise_at(slot, visible, view.scale);
    let lift = f32::from(is_hovered) * view.hover_lift_design.mul_add(view.scale, rise);
    let scale = f32::from(is_hovered).mul_add(view.hover_scale - 1.0, 1.0);
    let spread = views::HandFan::spread_for(fan_index, hovered_slot, view.scale);
    let entering = view.entering.contains(&card.entity);
    let fade_from = f32::from(!entering);
    let spawn_from = if entering { spawn } else { slot };
    let entity = card.entity;
    let report = view.on_hover.clone();
    let scale_card = card.clone();
    let is_hidden = view.hidden.contains(&card.entity);
    let images = cx
        .try_global::<cards::CardImageCache>()
        .cloned()
        .unwrap_or_else(cards::CardImageCache::offline);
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
                            gpui::Styled::opacity,
                        )
                        .child(div().with_spring(
                            ("hand-fan-scale", bits),
                            SpringAnimation::new(FAN_SPRING).to(scale).from(1.0),
                            move |element, scale| {
                                element.child(views::HandFan::fan_card_face(
                                    &scale_card,
                                    slot,
                                    spawn_from,
                                    visible,
                                    is_hovered,
                                    (
                                        scale * fan_scale,
                                        fan_scale,
                                        hover_scale,
                                        card_height_design,
                                        is_hidden,
                                    ),
                                    on_click.clone(),
                                    &images,
                                    scale_factor,
                                    renderer.clone(),
                                ))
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
                    .top(px(views::HandFan::rise_at(slot, visible, fan_scale)))
            },
        )
        .child(positioned_card)
        .into_any_element()
}

// no test_usage necessary
