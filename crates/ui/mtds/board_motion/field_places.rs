use crate::BoardMotion;
use crate::CardView;
use crate::PlacedCard;
use crate::View;
use crate::ZoneKind;
use crate::layout;

#[must_use]
pub fn field_places(board: &View, layout: &layout::BoardLayout) -> Vec<PlacedCard> {
    let mut placed: Vec<PlacedCard> = Vec::new();
    for (seat, player) in board.players.iter().enumerate() {
        let is_opponent = seat == 1;
        let mut slot_counter: u64 = 0;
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
            let mut unassigned: Vec<&CardView> = player.battlefield.iter().collect();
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
                let same_pile = |card: &CardView| {
                    card.name() == top.name()
                        && card.is_tapped() == top.is_tapped()
                        && card.counters == top.counters
                        && card.power_toughness == top.power_toughness
                        && card.printed_power_toughness == top.printed_power_toughness
                        && card.current_type_line == top.current_type_line
                        && card.colors == top.colors
                        && card.keywords == top.keywords
                        && card.gained_keywords == top.gained_keywords
                        && card.lost_keywords == top.lost_keywords
                        && card.mana_cost == top.mana_cost
                        && card.cost_now == top.cost_now
                };
                let slot_id = 10_000u64
                    .saturating_add(u64::try_from(seat).unwrap_or(u64::MAX).saturating_mul(1000))
                    .saturating_add(slot_counter);
                slot_counter = slot_counter.saturating_add(1);
                for (slot_index, rect) in rects.iter().copied().enumerate() {
                    let member = if slot_index == 0 {
                        unassigned.iter().position(|card| card.id == top.id).map_or_else(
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
    use crate::View;
    use crate::layout;
    use crate::testing::{PreviewBoardState, engine_for_preview};

    use super::field_places;

    #[test]
    fn test_usage() {
        let mut host = engine_for_preview(PreviewBoardState::BusyBoard);
        let board = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let placed = field_places(&board, &layout);
        assert_eq!(placed.len(), 21);
    }
}
