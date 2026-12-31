use crate::PlacedCard;
use crate::SLIDE_MS;
use crate::SlideMember;
use crate::SlideMotion;
use crate::ZoneKind;

#[must_use]
pub fn single_slide(old: &PlacedCard, new: &PlacedCard) -> SlideMotion {
    let pile_count = if new.zone == ZoneKind::Graveyard || new.zone == ZoneKind::Library {
        new.pile_count
    } else {
        0
    };
    SlideMotion {
        card: new.card.clone(),
        zone: new.zone,
        seat: new.seat,
        from_rect: old.rect,
        to_rect: new.rect,
        angle_degrees: new.angle_degrees,
        pile_count,
        members: vec![SlideMember {
            card: new.card.clone(),
            from_rect: old.rect,
            to_rect: new.rect,
        }],
        delay_ms: 0,
        duration_ms: SLIDE_MS,
    }
}

#[cfg(test)]
mod tests {
    use crate::BoardMotion;
    use crate::View;
    use crate::ZoneKind;
    use crate::layout;
    use crate::testing::{PreviewBoardState, engine_for_preview};

    use super::single_slide;

    #[test]
    fn test_usage() {
        let mut host = engine_for_preview(PreviewBoardState::Opening);
        let board = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let places = BoardMotion::placements(&board, &layout);
        let place =
            places.iter().find(|place| place.zone == ZoneKind::Library).expect("a library place");
        let slide = single_slide(place, place);
        assert_eq!(slide.zone, ZoneKind::Library);
        assert_eq!(slide.members.len(), 1);
    }
}
