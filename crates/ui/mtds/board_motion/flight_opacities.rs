use crate::BoardMotion;
use crate::FlightMotion;

#[must_use]
pub fn flight_opacities(flight: &FlightMotion, elapsed_ms: u32) -> (f32, f32) {
    let t = BoardMotion::ease_in_out(BoardMotion::local_t(
        elapsed_ms,
        flight.delay_ms,
        flight.duration_ms,
    ));
    let to = ((t - 0.4) / 0.2).clamp(0.0, 1.0);
    let from = if t < 0.6 {
        1.0
    } else {
        ((0.8 - t) / 0.2).clamp(0.0, 1.0)
    };
    (from, to)
}

#[cfg(test)]
mod tests {
    use crate::BoardMotion;
    use crate::FlightMotion;
    use crate::ZoneKind;
    use crate::layout;
    use crate::testing;

    use super::flight_opacities;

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
        for elapsed in (0..=240).step_by(8) {
            let (from, to) = BoardMotion::flight_opacities(&flight, elapsed);
            assert!(
                (from - 1.0).abs() < 0.001 || (to - 1.0).abs() < 0.001,
                "elapsed {elapsed}: from {from} to {to}"
            );
            assert!((0.0..=1.0).contains(&from) && (0.0..=1.0).contains(&to));
        }
        assert_eq!(flight_opacities(&flight, 0), (1.0, 0.0));
        assert_eq!(flight_opacities(&flight, 240), (0.0, 1.0));
        assert_eq!(flight_opacities(&flight, 120).0, 1.0);
        assert!(flight_opacities(&flight, 120).1 > 0.0);
    }
}
