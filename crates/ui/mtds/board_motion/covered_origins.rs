use bevy::prelude::Entity;

use crate::FlightMotion;
use crate::TapMotion;

#[must_use]
pub fn covered_origins(flights: &[FlightMotion], taps: &[TapMotion]) -> Vec<Entity> {
    let mut covered: Vec<Entity> = flights
        .iter()
        .map(|flight| flight.to_card.origin_entity)
        .chain(taps.iter().map(|tap| tap.to_card.origin_entity))
        .collect();
    covered.extend(
        flights
            .iter()
            .flat_map(|flight| flight.to_members.iter().map(|member| member.card.origin_entity))
            .chain(
                taps.iter()
                    .flat_map(|tap| tap.to_members.iter().map(|member| member.card.origin_entity)),
            ),
    );
    covered
}

#[cfg(test)]
mod tests {
    use crate::PileMember;
    use crate::TapMotion;
    use crate::layout;
    use crate::testing;

    use super::covered_origins;

    #[test]
    fn test_usage() {
        let card = testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let rect = layout::Rect {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        };
        let member = PileMember {
            card: card.clone(),
            from_rect: rect,
            to_rect: rect,
            angle_degrees: 0.0,
            slot_index: 0,
        };
        let tap = TapMotion {
            from_card: card.clone(),
            to_card: card,
            seat: 0,
            from_rect: rect,
            to_rect: rect,
            angle_from: 0.0,
            angle_to: 12.0,
            grey_from: 0.0,
            grey_to: 1.0,
            to_members: vec![member],
            to_slot_index: 1,
            to_slot_count: 2,
            delay_ms: 0,
            duration_ms: 160,
        };
        let covered = covered_origins(&[], &[tap]);
        assert_eq!(covered.len(), 2);
    }
}
