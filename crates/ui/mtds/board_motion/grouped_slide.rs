use crate::PlacedCard;
use crate::SLIDE_MS;
use crate::SlideMember;
use crate::SlideMotion;
use crate::ZoneKind;

#[must_use]
pub fn grouped_slide(group: &[(PlacedCard, PlacedCard)]) -> Option<SlideMotion> {
    group.first().map(|(first_old, first_new)| SlideMotion {
        card: first_new.card.clone(),
        zone: ZoneKind::Battlefield,
        seat: first_new.seat,
        from_rect: first_old.rect,
        to_rect: first_new.rect,
        angle_degrees: first_new.angle_degrees,
        pile_count: 0,
        members: group
            .iter()
            .map(|(old_place, place)| SlideMember {
                card: place.card.clone(),
                from_rect: old_place.rect,
                to_rect: place.rect,
            })
            .collect(),
        delay_ms: 0,
        duration_ms: SLIDE_MS,
    })
}

#[cfg(test)]
mod tests {
    use crate::BoardMotion;
    use crate::View;
    use crate::ZoneKind;
    use crate::layout;
    use crate::testing::{PreviewBoardState, engine_for_preview};

    use super::grouped_slide;

    #[test]
    fn test_usage() {
        let mut host = engine_for_preview(PreviewBoardState::BusyBoard);
        let board = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let places = BoardMotion::placements(&board, &layout);
        let field: Vec<_> = places
            .iter()
            .filter(|place| place.zone == ZoneKind::Battlefield)
            .take(2)
            .map(|place| (place.clone(), place.clone()))
            .collect();
        let slide = grouped_slide(&field).expect("a grouped slide");
        assert_eq!(slide.members.len(), 2);
        assert_eq!(grouped_slide(&[]), None);
    }
}
