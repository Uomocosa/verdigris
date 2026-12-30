use crate::BoardMotion;
use crate::BoardSnapshot;
use crate::FLIGHT_MS;
use crate::FlightMotion;
use crate::PlacedCard;

#[must_use]
pub fn flight_for(
    old_place: &PlacedCard,
    place: &PlacedCard,
    old: &BoardSnapshot,
    new: &BoardSnapshot,
) -> FlightMotion {
    FlightMotion {
        from_card: old_place.card.clone(),
        to_card: place.card.clone(),
        from_zone: old_place.zone,
        from_seat: old_place.seat,
        to_zone: place.zone,
        to_seat: place.seat,
        from_rect: old_place.rect,
        to_rect: place.rect,
        from_angle_degrees: old_place.angle_degrees,
        to_angle_degrees: place.angle_degrees,
        from_pile_count: BoardMotion::pile_top_count(old, old_place),
        to_pile_count: BoardMotion::pile_top_count(new, place),
        delay_ms: 0,
        duration_ms: FLIGHT_MS,
    }
}

#[cfg(test)]
mod tests {
    use crate::BoardMotion;
    use crate::layout;
    use crate::testing::{PreviewBoardState, engine_for_preview};

    use super::flight_for;

    #[test]
    fn test_usage() {
        let mut host = engine_for_preview(PreviewBoardState::Opening);
        let board = host.snapshot();
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let places = BoardMotion::placements(&board, &layout);
        let place = places.first().expect("a place");
        let flight = flight_for(place, place, &board, &board);
        assert_eq!(flight.duration_ms, crate::FLIGHT_MS);
    }
}
