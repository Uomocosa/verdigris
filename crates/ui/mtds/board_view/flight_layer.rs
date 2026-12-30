use gpui::{AnyElement, SvgRenderer};

use crate::BoardLayout;
use crate::BoardMotion;
use crate::BoardView;
use crate::FlightMotion;
use crate::cards;

pub fn flight_layer(
    flight: &FlightMotion,
    elapsed_ms: u32,
    layout: &BoardLayout,
    cache: &cards::CardImageCache,
    scale_factor: f32,
    renderer: &SvgRenderer,
) -> Vec<AnyElement> {
    let mut layers: Vec<AnyElement> = Vec::new();
    let rect = BoardMotion::flight_rect_at(flight, elapsed_ms);
    let (from_opacity, to_opacity) = BoardMotion::flight_opacities(flight, elapsed_ms);
    let eased = BoardMotion::ease_in_out(BoardMotion::local_t(
        elapsed_ms,
        flight.delay_ms,
        flight.duration_ms,
    ));
    let landed = elapsed_ms >= flight.delay_ms.saturating_add(flight.duration_ms);
    let below: Vec<_> = flight
        .to_members
        .iter()
        .filter(|member| member.slot_index < flight.to_slot_index)
        .cloned()
        .collect();
    let above: Vec<_> = flight
        .to_members
        .iter()
        .filter(|member| member.slot_index > flight.to_slot_index)
        .cloned()
        .collect();
    layers.extend(BoardView::pile_members_layer(
        &below,
        eased,
        cache,
        scale_factor,
        renderer,
    ));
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
    layers.extend(BoardView::pile_members_layer(
        &above,
        eased,
        cache,
        scale_factor,
        renderer,
    ));
    let badge_count =
        BoardMotion::pile_badge_count(flight.to_members.len(), flight.to_slot_count, landed);
    if let Some(badge) = BoardView::pile_badge_layer(
        &flight.to_members,
        eased,
        rect,
        flight.to_slot_index,
        badge_count,
        layout,
    ) {
        layers.push(badge);
    }
    layers
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gpui::SvgRenderer;

    use crate::BoardLayout;
    use crate::BoardMotion;
    use crate::FlightMotion;
    use crate::ZoneKind;
    use crate::cards::CardImageCache;
    use crate::layout;
    use crate::testing;

    use super::flight_layer;

    #[test]
    fn test_usage() {
        let card = testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let flight = FlightMotion {
            from_card: card.clone(),
            to_card: card,
            from_zone: ZoneKind::Hand,
            from_seat: 0,
            to_zone: ZoneKind::Battlefield,
            to_seat: 0,
            from_rect: layout::Rect {
                x: 0.0,
                y: 0.0,
                width: 10.0,
                height: 10.0,
            },
            to_rect: layout::Rect {
                x: 100.0,
                y: 0.0,
                width: 10.0,
                height: 10.0,
            },
            from_angle_degrees: 0.0,
            to_angle_degrees: 0.0,
            from_pile_count: 0,
            to_pile_count: 0,
            to_members: Vec::new(),
            to_slot_index: 0,
            to_slot_count: 1,
            delay_ms: 0,
            duration_ms: 240,
        };
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let layers = flight_layer(
            &flight,
            120,
            &layout,
            &CardImageCache::offline(),
            1.0,
            &SvgRenderer::new(Arc::new(())),
        );
        assert_eq!(layers.len(), 2);
        assert_eq!(BoardMotion::flight_opacities(&flight, 120).0, 1.0);
    }
}
