use crate::BoardMotion;

use crate::FlightMotion;
use crate::layout;

#[must_use]
pub fn flight_rect_at(flight: &FlightMotion, elapsed_ms: u32) -> layout::Rect {
    let t = BoardMotion::local_t(elapsed_ms, flight.delay_ms, flight.duration_ms);
    BoardMotion::lerp_rect(
        flight.from_rect,
        flight.to_rect,
        BoardMotion::ease_in_out(t),
    )
}

#[cfg(test)]
mod tests {
    use crate::FlightMotion;
    use crate::layout;
    use crate::testing;

    use crate::{BoardMotion, ZoneKind};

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
                width: 100.0,
                height: 100.0,
            },
            to_rect: layout::Rect {
                x: 200.0,
                y: 0.0,
                width: 100.0,
                height: 100.0,
            },
            from_angle_degrees: 0.0,
            to_angle_degrees: 0.0,
            from_pile_count: 0,
            to_pile_count: 0,
            to_members: Vec::new(),
            to_slot_index: 0,
            to_slot_count: 1,
            delay_ms: 40,
            duration_ms: 240,
        };
        assert_eq!(BoardMotion::flight_rect_at(&flight, 0).x, 0.0);
        assert_eq!(BoardMotion::flight_rect_at(&flight, 160).x, 100.0);
        assert_eq!(BoardMotion::flight_rect_at(&flight, 280).x, 200.0);
    }
}
