use crate::BoardMotion;

use crate::FlightMotion;

#[must_use]
pub fn flight_angle_at(flight: &FlightMotion, elapsed_ms: u32) -> f32 {
    let t = BoardMotion::local_t(elapsed_ms, flight.delay_ms, flight.duration_ms);
    let eased = BoardMotion::ease_in_out(t);
    flight.from_angle_degrees.mul_add(1.0 - eased, flight.to_angle_degrees * eased).round()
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
            to_angle_degrees: 12.0,
            from_pile_count: 0,
            to_pile_count: 0,
            to_members: Vec::new(),
            to_slot_index: 0,
            to_slot_count: 1,
            delay_ms: 40,
            duration_ms: 240,
        };
        assert_eq!(BoardMotion::flight_angle_at(&flight, 0), 0.0);
        assert_eq!(BoardMotion::flight_angle_at(&flight, 160), 6.0);
        assert_eq!(BoardMotion::flight_angle_at(&flight, 280), 12.0);
    }
}
