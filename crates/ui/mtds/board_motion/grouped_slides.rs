use crate::BoardMotion;
use crate::PlacedCard;
use crate::SlideMotion;
use crate::ZoneKind;

#[must_use]
pub fn grouped_slides(slide_places: Vec<(PlacedCard, PlacedCard)>) -> Vec<SlideMotion> {
    let mut slides: Vec<SlideMotion> = Vec::new();
    let mut slot_groups: Vec<(u64, Vec<(PlacedCard, PlacedCard)>)> = Vec::new();
    for (old_place, place) in slide_places {
        if place.zone == ZoneKind::Battlefield && place.slot_count >= 2 {
            if let Some((_, group)) = slot_groups.iter_mut().find(|(id, _)| *id == place.slot_id) {
                group.push((old_place, place));
            } else {
                slot_groups.push((place.slot_id, vec![(old_place, place)]));
            }
        } else {
            slides.push(BoardMotion::single_slide(&old_place, &place));
        }
    }
    for (_, group) in slot_groups {
        if let Some(slide) = BoardMotion::grouped_slide(&group) {
            slides.push(slide);
        }
    }
    slides
}

#[cfg(test)]
mod tests {
    use crate::BoardMotion;
    use crate::View;
    use crate::ZoneKind;
    use crate::layout;
    use crate::testing::{PreviewBoardState, engine_for_preview};

    use super::grouped_slides;

    #[test]
    fn test_usage() {
        let mut host = engine_for_preview(PreviewBoardState::BusyBoard);
        let board = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let places = BoardMotion::placements(&board, &layout);
        let pairs: Vec<_> = places
            .iter()
            .filter(|place| place.zone == ZoneKind::Battlefield && place.slot_count >= 2)
            .take(2)
            .map(|place| (place.clone(), place.clone()))
            .collect();
        let slides = grouped_slides(pairs);
        assert_eq!(slides.len(), 1);
        assert!(slides[0].members.len() >= 2);
    }
}
