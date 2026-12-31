use crate::PileMember;
use crate::PlacedCard;
use crate::ZoneKind;

#[must_use]
pub fn pile_members(
    new_places: &[PlacedCard],
    old_places: &[PlacedCard],
    subject: &PlacedCard,
) -> Vec<PileMember> {
    if subject.zone != ZoneKind::Battlefield || subject.slot_count < 2 {
        return Vec::new();
    }
    new_places
        .iter()
        .filter(|place| {
            place.zone == ZoneKind::Battlefield
                && place.slot_id == subject.slot_id
                && place.card.origin_id != subject.card.origin_id
        })
        .map(|place| PileMember {
            card: place.card.clone(),
            from_rect: old_places
                .iter()
                .find(|old| old.card.origin_id == place.card.origin_id)
                .map_or(place.rect, |old| old.rect),
            to_rect: place.rect,
            angle_degrees: place.angle_degrees,
            slot_index: place.slot_index,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::View;
    use crate::ZoneKind;
    use crate::layout;
    use crate::testing::{PreviewBoardState, engine_for_preview};

    use crate::BoardMotion;

    use super::pile_members;

    #[test]
    fn test_usage() {
        let mut host = engine_for_preview(PreviewBoardState::BusyBoard);
        let board = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let places = BoardMotion::placements(&board, &layout);
        let subject = places
            .iter()
            .find(|place| place.zone == ZoneKind::Battlefield && place.slot_count >= 2)
            .expect("a pile place");
        let members = pile_members(&places, &places, subject);
        assert_eq!(members.len(), subject.slot_count - 1);
        assert!(members.iter().all(|member| member.slot_index != subject.slot_index));
        let single = places
            .iter()
            .find(|place| place.zone == ZoneKind::Battlefield && place.slot_count == 1)
            .expect("a single place");
        assert_eq!(pile_members(&places, &places, single).len(), 0);
    }
}
