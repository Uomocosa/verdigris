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
    let angle = BoardMotion::flight_angle_at(flight, elapsed_ms);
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
                angle,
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
                angle,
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
    use crate::cards::{self, CardImageCache};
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

    #[test]
    fn two_flights_mid_fade_stay_inside_their_rects() {
        struct OverlayView {
            flights: Vec<FlightMotion>,
        }

        impl gpui::Render for OverlayView {
            fn render(
                &mut self,
                _window: &mut gpui::Window,
                cx: &mut gpui::Context<Self>,
            ) -> impl gpui::IntoElement {
                use gpui::{ParentElement as _, Styled as _};
                let layout = BoardLayout::from_viewport(1280.0, 800.0);
                let cache = CardImageCache::offline();
                let layers: Vec<gpui::AnyElement> = self
                    .flights
                    .iter()
                    .flat_map(|flight| {
                        flight_layer(flight, 160, &layout, &cache, 1.0, &cx.svg_renderer())
                    })
                    .collect();
                gpui::div().relative().size_full().bg(gpui::rgb(0x0010_2030)).children(layers)
            }
        }

        let card =
            testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedGrizzlyBears);
        let rect = |x: f32, y: f32, width: f32, height: f32| layout::Rect {
            x,
            y,
            width,
            height,
        };
        let first = FlightMotion {
            from_card: card.clone(),
            to_card: card,
            from_zone: ZoneKind::Hand,
            from_seat: 0,
            to_zone: ZoneKind::Battlefield,
            to_seat: 0,
            from_rect: rect(100.0, 100.0, 62.0, 87.0),
            to_rect: rect(400.0, 300.0, 110.0, 86.0),
            from_angle_degrees: 0.0,
            to_angle_degrees: 12.0,
            from_pile_count: 0,
            to_pile_count: 0,
            to_members: Vec::new(),
            to_slot_index: 0,
            to_slot_count: 1,
            delay_ms: 0,
            duration_ms: 240,
        };
        let mut second = first.clone();
        second.from_rect = rect(200.0, 500.0, 62.0, 87.0);
        second.to_rect = rect(800.0, 150.0, 110.0, 86.0);
        second.delay_ms = 40;
        let flights = vec![first, second];
        let capture = |flights: Vec<FlightMotion>| {
            let mut preview =
                lele_gpui_preview::HeadlessPreview::try_from_parts(1280, 800, |_, cx| {
                    use gpui::AppContext as _;
                    cx.new(|_| OverlayView { flights })
                })
                .expect("headless preview");
            preview.run_until_parked();
            preview.capture_screenshot().expect("screenshot")
        };
        let blank = capture(Vec::new());
        let moving = capture(flights.clone());
        let inside_any = |x: u32, y: u32| {
            let fx = f32::from(u16::try_from(x).expect("x in window"));
            let fy = f32::from(u16::try_from(y).expect("y in window"));
            flights.iter().any(|flight| {
                let at = BoardMotion::flight_rect_at(flight, 160);
                let (rot_w, rot_h) = cards::TiltedImage::rotated_bounds(at.width, at.height, 12.0);
                (fx - at.width.mul_add(0.5, at.x)).abs() <= rot_w.mul_add(0.5, 48.0)
                    && (fy - at.height.mul_add(0.5, at.y)).abs() <= rot_h.mul_add(0.5, 48.0)
            })
        };
        let (changed, outside) = moving.pixels().zip(blank.pixels()).enumerate().fold(
            (0_usize, 0_usize),
            |(changed, outside), (index, (a, b))| {
                let x = u32::try_from(index % 1280).expect("x in window");
                let y = u32::try_from(index / 1280).expect("y in window");
                if a == b {
                    (changed, outside)
                } else {
                    (changed + 1, outside + usize::from(!inside_any(x, y)))
                }
            },
        );
        assert!(changed > 0, "mid-fade flights drew nothing");
        assert_eq!(
            outside, 0,
            "changed pixels outside the flying rects + shadow"
        );
    }
}
