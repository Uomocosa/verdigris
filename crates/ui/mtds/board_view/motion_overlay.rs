use gpui::{AnyElement, IntoElement, ParentElement, Styled, SvgRenderer, div};

use crate::BoardLayout;
use crate::BoardMotion;
use crate::BoardView;
use crate::cards;

pub fn motion_overlay(
    motion: &BoardMotion,
    elapsed_ms: u32,
    layout: &BoardLayout,
    scale_factor: f32,
    cache: &cards::CardImageCache,
    renderer: &SvgRenderer,
) -> AnyElement {
    let mut layers: Vec<AnyElement> = Vec::new();
    for flight in &motion.flights {
        let rect = BoardMotion::flight_rect_at(flight, elapsed_ms);
        let t = BoardMotion::local_t(elapsed_ms, flight.delay_ms, flight.duration_ms);
        let eased = BoardMotion::ease_in_out(t);
        let from_opacity = ((0.6 - eased) / 0.2).clamp(0.0, 1.0);
        let to_opacity = ((eased - 0.4) / 0.2).clamp(0.0, 1.0);
        if from_opacity > 0.0 {
            layers.push(BoardView::with_opacity(
                BoardView::card_layer(
                    &flight.from_card,
                    flight.from_zone,
                    rect,
                    flight.from_angle_degrees,
                    flight.from_pile_count,
                    flight.from_rect.width,
                    cache,
                    scale_factor,
                    renderer,
                ),
                from_opacity,
            ));
        }
        if to_opacity > 0.0 {
            layers.push(BoardView::with_opacity(
                BoardView::card_layer(
                    &flight.to_card,
                    flight.to_zone,
                    rect,
                    flight.to_angle_degrees,
                    flight.to_pile_count,
                    flight.to_rect.width,
                    cache,
                    scale_factor,
                    renderer,
                ),
                to_opacity,
            ));
        }
    }
    for tap in &motion.taps {
        layers.push(BoardView::tap_layer(tap, elapsed_ms, cache, scale_factor));
    }
    for slide in &motion.slides {
        if slide.members.len() >= 2 {
            layers.extend(BoardView::group_slide_layer(
                slide,
                elapsed_ms,
                layout,
                cache,
                scale_factor,
                renderer,
            ));
        } else {
            let rect = BoardMotion::slide_rect_at(slide, elapsed_ms);
            layers.push(BoardView::card_layer(
                &slide.card,
                slide.zone,
                rect,
                slide.angle_degrees,
                slide.pile_count,
                slide.to_rect.width,
                cache,
                scale_factor,
                renderer,
            ));
        }
    }
    div().absolute().inset_0().children(layers).into_any_element()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gpui::SvgRenderer;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::BoardLayout;
    use crate::CardVisibility;
    use crate::ZoneKind;
    use crate::cards;
    use crate::layout::Rect;
    use crate::motion::{BoardMotion, FlightMotion, SlideMember, SlideMotion, TapMotion};
    use crate::testing::PreviewCard;

    use super::motion_overlay;

    #[test]
    fn test_usage() {
        let cache = cards::CardImageCache::offline();
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let renderer = SvgRenderer::new(Arc::new(()));
        motion_overlay(&BoardMotion::default(), 0, &layout, 1.0, &cache, &renderer);
        let rect = Rect {
            x: 10.0,
            y: 20.0,
            width: 150.0,
            height: 209.0,
        };
        let mut from = PreviewCard::new((GRIZZLY_BEARS.definition)()).build();
        from.visibility = CardVisibility::Back;
        let to = PreviewCard::new((GRIZZLY_BEARS.definition)()).build();
        let motion = BoardMotion {
            generation: 1,
            flights: vec![FlightMotion {
                from_card: from,
                to_card: to.clone(),
                from_zone: ZoneKind::Library,
                from_seat: 1,
                to_zone: ZoneKind::Hand,
                to_seat: 1,
                from_rect: rect,
                to_rect: Rect {
                    x: 500.0,
                    y: 20.0,
                    width: 62.0,
                    height: 87.0,
                },
                from_angle_degrees: 0.0,
                to_angle_degrees: 0.0,
                from_pile_count: 0,
                to_pile_count: 0,
                delay_ms: 0,
                duration_ms: 240,
            }],
            taps: vec![TapMotion {
                from_card: to.clone(),
                to_card: to.clone(),
                seat: 0,
                from_rect: rect,
                to_rect: rect,
                angle_from: 0.0,
                angle_to: 12.0,
                grey_from: 0.0,
                grey_to: 1.0,
                delay_ms: 0,
                duration_ms: 160,
            }],
            slides: vec![SlideMotion {
                card: to.clone(),
                zone: ZoneKind::Battlefield,
                seat: 0,
                from_rect: rect,
                to_rect: rect,
                angle_degrees: 12.0,
                pile_count: 0,
                members: vec![
                    SlideMember {
                        card: to.clone(),
                        from_rect: rect,
                        to_rect: rect,
                    },
                    SlideMember {
                        card: to,
                        from_rect: rect,
                        to_rect: rect,
                    },
                ],
                delay_ms: 0,
                duration_ms: 200,
            }],
            life: Vec::new(),
        };
        motion_overlay(&motion, 120, &layout, 1.0, &cache, &renderer);
        motion_overlay(&motion, 240, &layout, 1.0, &cache, &renderer);
        assert_eq!(motion.flights.len(), 1);
    }
}
