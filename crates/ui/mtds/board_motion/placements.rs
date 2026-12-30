use crate::BoardMotion;

use crate::CardVisibility;
use crate::layout;
use crate::{BoardSnapshot, CardSnapshot};
use crate::{PlacedCard, ZoneKind};

#[must_use]
pub fn placements(board: &BoardSnapshot, layout: &layout::BoardLayout) -> Vec<PlacedCard> {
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
            placed.push(PlacedCard {
                card: (*card).clone(),
                seat,
                zone: ZoneKind::Hand,
                rect,
            });
        }
        for card in &player.graveyard {
            placed.push(PlacedCard {
                card: card.clone(),
                seat,
                zone: ZoneKind::Graveyard,
                rect: layout.pile_rect(is_opponent, true),
            });
        }
        for (row, slots) in layout.rows(&player.battlefield) {
            let widths: Vec<f32> =
                slots.iter().map(|slot| layout.slot_design_width(row, slot)).collect();
            let (factor, gap, first_left) = layout.row_layout(row, is_opponent, &widths);
            let (row_width, row_height) = layout.field_card_size(row);
            let card_width = row_width * factor * layout.scale;
            let card_height = row_height * factor * layout.scale;
            let centre_y =
                (row_height * layout.scale).mul_add(0.5, layout.row_top_y(row, is_opponent));
            let mut cursor = first_left;
            let mut unassigned: Vec<&CardSnapshot> = player.battlefield.iter().collect();
            for slot in &slots {
                let (top, count) = match slot {
                    layout::FieldSlot::Single(card) => (card, 1),
                    layout::FieldSlot::Group { top, count } => (top, *count),
                };
                let (rects, box_width) = BoardMotion::slot_rects(
                    layout,
                    top,
                    count,
                    card_width,
                    card_height,
                    cursor,
                    centre_y,
                );
                let same_pile = |card: &CardSnapshot| {
                    card.name() == top.name()
                        && card.is_tapped() == top.is_tapped()
                        && card.counters == top.counters
                        && card.current_power_toughness == top.current_power_toughness
                        && card.current_characteristics == top.current_characteristics
                };
                for rect in rects {
                    let member = unassigned.iter().position(|card| same_pile(card)).map_or_else(
                        || top.clone(),
                        |position| unassigned.remove(position).clone(),
                    );
                    placed.push(PlacedCard {
                        card: member,
                        seat,
                        zone: ZoneKind::Battlefield,
                        rect,
                    });
                }
                cursor += box_width + gap;
            }
        }
    }
    placed
}

#[cfg(test)]
mod tests {
    use crate::ZoneKind;
    use crate::layout;
    use crate::testing;
    use testing::{PreviewBoardState, engine_for_preview};

    use crate::BoardMotion;

    #[test]
    fn test_usage() {
        let mut host = engine_for_preview(PreviewBoardState::BusyBoard);
        let board = host.snapshot();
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
