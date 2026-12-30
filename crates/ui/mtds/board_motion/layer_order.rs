use crate::BoardMotion;
use crate::MotionLayer;

#[must_use]
pub fn layer_order(state: &BoardMotion) -> Vec<MotionLayer> {
    let mut order: Vec<MotionLayer> =
        state.slides.iter().enumerate().map(|(index, _)| MotionLayer::Slide(index)).collect();
    order.extend(state.taps.iter().enumerate().map(|(index, _)| MotionLayer::Tap(index)));
    let mut flights: Vec<usize> = (0..state.flights.len()).collect();
    flights.sort_by_key(|index| {
        (
            state.flights.get(*index).map_or(0, |flight| flight.delay_ms),
            *index,
        )
    });
    order.extend(flights.into_iter().map(MotionLayer::Flight));
    order
}

#[cfg(test)]
mod tests {
    use crate::BoardMotion;
    use crate::FlightMotion;
    use crate::MotionLayer;
    use crate::SlideMotion;
    use crate::TapMotion;
    use crate::ZoneKind;
    use crate::layout;
    use crate::testing;

    use super::layer_order;

    #[test]
    fn test_usage() {
        fn flight(delay_ms: u32) -> FlightMotion {
            let card =
                testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
            FlightMotion {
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
                delay_ms,
                duration_ms: 240,
            }
        }
        let card = testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let rect = layout::Rect {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        };
        let motion = BoardMotion {
            generation: 0,
            flights: vec![flight(80), flight(0), flight(40)],
            taps: vec![TapMotion {
                from_card: card.clone(),
                to_card: card.clone(),
                seat: 0,
                from_rect: rect,
                to_rect: rect,
                angle_from: 0.0,
                angle_to: 12.0,
                grey_from: 0.0,
                grey_to: 1.0,
                to_members: Vec::new(),
                to_slot_index: 0,
                to_slot_count: 1,
                delay_ms: 0,
                duration_ms: 160,
            }],
            slides: vec![SlideMotion {
                card,
                zone: ZoneKind::Battlefield,
                seat: 0,
                from_rect: rect,
                to_rect: rect,
                angle_degrees: 0.0,
                pile_count: 0,
                members: Vec::new(),
                delay_ms: 0,
                duration_ms: 200,
            }],
            life: Vec::new(),
        };
        assert_eq!(
            layer_order(&motion),
            vec![
                MotionLayer::Slide(0),
                MotionLayer::Tap(0),
                MotionLayer::Flight(1),
                MotionLayer::Flight(2),
                MotionLayer::Flight(0),
            ]
        );
        assert_eq!(BoardMotion::layer_order(&BoardMotion::default()).len(), 0);
    }
}
