use crate::{BoardMotion, LIFE_MS};

#[must_use]
pub fn total_ms(state: &BoardMotion) -> u32 {
    let flights =
        state.flights.iter().map(|flight| flight.delay_ms.saturating_add(flight.duration_ms));
    let taps = state.taps.iter().map(|tap| tap.delay_ms.saturating_add(tap.duration_ms));
    let slides = state.slides.iter().map(|slide| slide.delay_ms.saturating_add(slide.duration_ms));
    let life =
        state.life.iter().map(|motion| motion.delay_ms.saturating_add(LIFE_MS)).max().unwrap_or(0);
    flights.chain(taps).chain(slides).max().unwrap_or(0).max(life)
}

#[cfg(test)]
mod tests {
    use crate::layout;
    use crate::testing;
    use crate::{BoardMotion, FlightMotion, ZoneKind};

    #[test]
    fn test_usage() {
        assert_eq!(BoardMotion::total_ms(&BoardMotion::default()), 0);
        let card = testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let rect = layout::Rect {
            x: 0.0,
            y: 0.0,
            width: 1.0,
            height: 1.0,
        };
        let state = BoardMotion {
            generation: 1,
            flights: vec![FlightMotion {
                from_card: card.clone(),
                to_card: card,
                from_zone: ZoneKind::Hand,
                from_seat: 0,
                to_zone: ZoneKind::Battlefield,
                to_seat: 0,
                from_rect: rect,
                to_rect: rect,
                from_angle_degrees: 0.0,
                to_angle_degrees: 0.0,
                from_pile_count: 0,
                to_pile_count: 0,
                to_members: Vec::new(),
                to_slot_index: 0,
                to_slot_count: 1,
                delay_ms: 160,
                duration_ms: 240,
            }],
            taps: Vec::new(),
            slides: Vec::new(),
            life: Vec::new(),
        };
        assert_eq!(BoardMotion::total_ms(&state), 400);
    }
}
