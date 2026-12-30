use crate::BoardMotion;
use crate::BoardSnapshot;
use crate::CardSnapshot;
use crate::PlacedCard;
use crate::ZoneKind;
use crate::layout;

#[must_use]
pub fn field_places(board: &BoardSnapshot, layout: &layout::BoardLayout) -> Vec<PlacedCard> {
    let mut placed: Vec<PlacedCard> = Vec::new();
    for (seat, player) in board.players.iter().enumerate() {
        let is_opponent = seat == 1;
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
            let mut slot_counter: u64 = 0;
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
                let slot_id = 10_000u64
                    .saturating_add(u64::try_from(seat).unwrap_or(u64::MAX).saturating_mul(1000))
                    .saturating_add(slot_counter);
                slot_counter = slot_counter.saturating_add(1);
                for (slot_index, rect) in rects.iter().copied().enumerate() {
                    let member = if slot_index == 0 {
                        unassigned.iter().position(|card| card.entity == top.entity).map_or_else(
                            || top.clone(),
                            |position| unassigned.remove(position).clone(),
                        )
                    } else {
                        unassigned.iter().position(|card| same_pile(card)).map_or_else(
                            || top.clone(),
                            |position| unassigned.remove(position).clone(),
                        )
                    };
                    placed.push(PlacedCard {
                        card: member,
                        seat,
                        zone: ZoneKind::Battlefield,
                        rect,
                        angle_degrees: if top.is_tapped() {
                            layout::TAPPED_CARD_DEG
                        } else {
                            0.0
                        },
                        slot_id,
                        slot_index,
                        slot_count: count,
                        pile_count: 0,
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
    use crate::layout;
    use crate::testing::{PreviewBoardState, engine_for_preview};

    use super::field_places;

    #[test]
    fn test_usage() {
        let mut host = engine_for_preview(PreviewBoardState::BusyBoard);
        let board = host.snapshot();
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let placed = field_places(&board, &layout);
        assert_eq!(placed.len(), 21);
    }
}
