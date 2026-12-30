use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};

use crate::BoardMotion;
use crate::BoardView;
use crate::cards;

pub fn motion_overlay(
    motion: &BoardMotion,
    elapsed_ms: u32,
    scale_factor: f32,
    cache: &cards::CardImageCache,
) -> AnyElement {
    let mut layers: Vec<AnyElement> = Vec::new();
    for flight in &motion.flights {
        let rect = BoardMotion::flight_rect_at(flight, elapsed_ms);
        let t = BoardMotion::local_t(elapsed_ms, flight.delay_ms, flight.duration_ms);
        let eased = BoardMotion::ease_in_out(t);
        let from_opacity = ((0.6 - eased) / 0.2).clamp(0.0, 1.0);
        let to_opacity = ((eased - 0.4) / 0.2).clamp(0.0, 1.0);
        if from_opacity > 0.0 {
            layers.push(BoardView::at_rect(
                BoardView::with_opacity(
                    BoardView::card_layer(
                        &flight.from_card,
                        flight.from_zone,
                        rect,
                        cache,
                        scale_factor,
                    ),
                    from_opacity,
                ),
                rect,
            ));
        }
        if to_opacity > 0.0 {
            layers.push(BoardView::at_rect(
                BoardView::with_opacity(
                    BoardView::card_layer(
                        &flight.to_card,
                        flight.to_zone,
                        rect,
                        cache,
                        scale_factor,
                    ),
                    to_opacity,
                ),
                rect,
            ));
        }
    }
    for tap in &motion.taps {
        let rect = BoardMotion::tap_rect_at(tap, elapsed_ms);
        let angle = BoardMotion::angle_at(tap, elapsed_ms);
        let grey = BoardMotion::grey_at(tap, elapsed_ms);
        let centre_x = rect.width.mul_add(0.5, rect.x);
        let centre_y = rect.height.mul_add(0.5, rect.y);
        let (rotated_width, rotated_height) =
            cards::TiltedImage::rotated_bounds(rect.width, rect.height, angle);
        let plain = tap.to_card.clone().with_tapped(false);
        let tapped = tap.to_card.clone().with_tapped(true);
        layers.push(
            div()
                .absolute()
                .left(px(rotated_width.mul_add(-0.5, centre_x)))
                .top(px(rotated_height.mul_add(-0.5, centre_y)))
                .w(px(rotated_width))
                .h(px(rotated_height))
                .child(BoardView::at_centre(
                    BoardView::battlefield_picture(&plain, rect, angle, cache, scale_factor),
                    rect,
                    rotated_width,
                    rotated_height,
                ))
                .child(BoardView::with_opacity(
                    BoardView::at_centre(
                        BoardView::battlefield_picture(&tapped, rect, angle, cache, scale_factor),
                        rect,
                        rotated_width,
                        rotated_height,
                    ),
                    grey,
                ))
                .into_any_element(),
        );
    }
    for slide in &motion.slides {
        let rect = BoardMotion::slide_rect_at(slide, elapsed_ms);
        layers.push(BoardView::at_rect(
            BoardView::card_layer(&slide.card, slide.zone, rect, cache, scale_factor),
            rect,
        ));
    }
    div().absolute().inset_0().children(layers).into_any_element()
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::CardVisibility;
    use crate::cards;
    use crate::layout::Rect;
    use crate::motion::{BoardMotion, FlightMotion, TapMotion, ZoneKind};
    use crate::testing::PreviewCard;

    use super::motion_overlay;

    #[test]
    fn test_usage() {
        let cache = cards::CardImageCache::offline();
        motion_overlay(&BoardMotion::default(), 0, 1.0, &cache);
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
                delay_ms: 0,
                duration_ms: 240,
            }],
            taps: vec![TapMotion {
                from_card: to.clone(),
                to_card: to,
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
            slides: Vec::new(),
            life: Vec::new(),
        };
        motion_overlay(&motion, 120, 1.0, &cache);
        motion_overlay(&motion, 240, 1.0, &cache);
        assert_eq!(motion.flights.len(), 1);
    }
}
