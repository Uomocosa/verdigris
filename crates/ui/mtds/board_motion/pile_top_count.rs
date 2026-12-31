use crate::BoardSnapshot;
use crate::PlacedCard;
use crate::ZoneKind;

#[must_use]
pub fn pile_top_count(board: &BoardSnapshot, place: &PlacedCard) -> usize {
    let Some(player) = board.players.get(place.seat) else {
        return 0;
    };
    let cards = match place.zone {
        ZoneKind::Library => &player.library,
        ZoneKind::Graveyard => &player.graveyard,
        _ => return 0,
    };
    if cards.last().is_some_and(|card| card.origin_entity == place.card.origin_entity) {
        cards.len()
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use crate::BoardMotion;
    use crate::ZoneKind;
    use crate::layout;
    use crate::testing::{PreviewBoardState, engine_for_preview};

    use super::pile_top_count;

    #[test]
    fn test_usage() {
        let mut host = engine_for_preview(PreviewBoardState::Opening);
        let board = host.snapshot(0);
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let places = BoardMotion::placements(&board, &layout);
        let library =
            places.iter().find(|place| place.zone == ZoneKind::Library).expect("a library place");
        assert_eq!(pile_top_count(&board, library), 0);
        assert!(places.len() > 1);
    }
}
