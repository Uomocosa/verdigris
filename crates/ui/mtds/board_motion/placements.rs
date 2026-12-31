use crate::BoardMotion;

use crate::CardVisibility;
use crate::View;
use crate::layout;
use crate::views;
use crate::{PlacedCard, ZoneKind};

#[must_use]
pub fn placements(board: &View, layout: &layout::BoardLayout) -> Vec<PlacedCard> {
    let mut placed = Vec::new();
    for (seat, player) in board.players.iter().enumerate() {
        let is_opponent = seat == 1;
        let library_rect = layout.pile_rect(is_opponent, false);
        for card in &player.library {
            placed.push(PlacedCard {
                card: card.clone(),
                seat,
                zone: ZoneKind::Library,
                rect: library_rect,
                angle_degrees: 0.0,
                slot_id: u64::try_from(seat).unwrap_or(u64::MAX).saturating_mul(2),
                slot_index: 0,
                slot_count: 1,
                pile_count: player.library.len(),
            });
        }
        let shown: Vec<_> =
            player.hand.iter().filter(|card| card.visibility != CardVisibility::Hidden).collect();
        for (index, card) in shown.iter().enumerate() {
            let rect = if is_opponent {
                layout.opponent_hand_card_rect(index, shown.len())
            } else {
                layout.hand_card_rect(index, shown.len())
            };
            let angle_degrees = if is_opponent {
                0.0
            } else {
                let index_f = f32::from(u16::try_from(index).unwrap_or(u16::MAX));
                views::HandFan::tilt_at(index_f, shown.len())
            };
            placed.push(PlacedCard {
                card: (*card).clone(),
                seat,
                zone: ZoneKind::Hand,
                rect,
                angle_degrees,
                slot_id: 1000u64
                    .saturating_add(u64::try_from(seat).unwrap_or(u64::MAX).saturating_mul(100))
                    .saturating_add(u64::try_from(index).unwrap_or(u64::MAX)),
                slot_index: index,
                slot_count: shown.len(),
                pile_count: 0,
            });
        }
        for card in &player.graveyard {
            placed.push(PlacedCard {
                card: card.clone(),
                seat,
                zone: ZoneKind::Graveyard,
                rect: layout.pile_rect(is_opponent, true),
                angle_degrees: 0.0,
                slot_id: u64::try_from(seat)
                    .unwrap_or(u64::MAX)
                    .saturating_mul(2)
                    .saturating_add(1),
                slot_index: 0,
                slot_count: 1,
                pile_count: player.graveyard.len(),
            });
        }
    }
    placed.extend(BoardMotion::field_places(board, layout));
    placed
}

#[cfg(test)]
mod tests {
    use crate::View;
    use crate::ZoneKind;
    use crate::layout;
    use crate::testing;
    use testing::{PreviewBoardState, engine_for_preview};

    use crate::BoardMotion;

    #[test]
    fn test_usage() {
        let mut host = engine_for_preview(PreviewBoardState::BusyBoard);
        let board = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let placed = BoardMotion::placements(&board, &layout);
        let hand = placed
            .iter()
            .find(|place| place.seat == 0 && place.zone == ZoneKind::Hand)
            .expect("own hand placed");
        assert_eq!(
            hand.rect,
            layout.hand_card_rect(0, board.players[0].hand.len())
        );
        let field = placed.iter().filter(|place| place.zone == ZoneKind::Battlefield).count();
        assert_eq!(field, 21);
        assert!(
            placed.iter().filter(|place| place.zone == ZoneKind::Battlefield).all(|place| place
                .rect
                .x
                >= 0.0
                && place.rect.y >= 0.0)
        );
        let library = placed.iter().filter(|place| place.zone == ZoneKind::Library).count();
        assert_eq!(
            library,
            board.players.iter().map(|player| player.library.len()).sum::<usize>()
        );
    }
}
