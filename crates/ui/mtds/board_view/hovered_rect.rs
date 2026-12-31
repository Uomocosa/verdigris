use crate::cards;
use crate::layout;
use crate::views;
use crate::{BoardSnapshot, CardSnapshot};

pub fn hovered_rect(
    board: &BoardSnapshot,
    layout: &layout::BoardLayout,
    card: &CardSnapshot,
) -> layout::Rect {
    for (side, player) in board.players.iter().enumerate() {
        let is_opponent = side == 1;
        for (row, slots) in layout.rows(&player.battlefield) {
            let widths: Vec<f32> =
                slots.iter().map(|slot| layout.slot_design_width(row, slot)).collect();
            let (factor, gap, first_left) = layout.row_layout(row, is_opponent, &widths);
            let (row_width, row_height) = layout.field_card_size(row);
            let card_width = row_width * factor * layout.scale;
            let card_height = cards::BattlefieldCard::height_for(card_width);
            let centre_y =
                (row_height * layout.scale).mul_add(0.5, layout.row_top_y(row, is_opponent));
            let mut cursor = first_left;
            for slot in &slots {
                let (top, count) = match slot {
                    layout::FieldSlot::Single(top) => (top, 1),
                    layout::FieldSlot::Group { top, count } => (top, *count),
                };
                let (base_width, base_height) = if top.is_tapped() {
                    cards::TiltedImage::rotated_bounds(
                        card_width,
                        card_height,
                        views::TAPPED_TILT_DEG,
                    )
                } else {
                    (card_width, card_height)
                };
                let (box_width, box_height) = if count <= 1 {
                    (base_width, base_height)
                } else {
                    let (back_width, _back_height) =
                        layout.field_card_size(layout::FieldRow::Lands);
                    let unit = card_width / back_width;
                    let steps =
                        f32::from(u16::try_from(count.saturating_sub(1)).unwrap_or(u16::MAX));
                    let extra_x = if count == 2 {
                        layout::LAND_PAIR_STEP_X
                    } else {
                        layout::LAND_PILE_STEP_X * steps
                    };
                    let extra_y = if count == 2 {
                        0.0
                    } else {
                        layout::LAND_PILE_STEP_Y * steps
                    };
                    (
                        f32::mul_add(extra_x, unit, base_width),
                        f32::mul_add(extra_y, unit, base_height),
                    )
                };
                if top.entity == card.entity {
                    return layout::Rect {
                        x: cursor,
                        y: box_height.mul_add(-0.5, centre_y),
                        width: box_width,
                        height: box_height,
                    };
                }
                cursor += box_width + gap;
            }
        }
        if let Some(index) = player.hand.iter().position(|hand| hand.entity == card.entity) {
            return if is_opponent {
                layout.opponent_hand_card_rect(index, player.hand.len())
            } else {
                layout.hand_card_rect(index, player.hand.len())
            };
        }
        if player.library.iter().any(|pile| pile.entity == card.entity)
            || player.graveyard.iter().any(|pile| pile.entity == card.entity)
        {
            let graveyard = player.graveyard.iter().any(|pile| pile.entity == card.entity);
            return layout.pile_rect(is_opponent, graveyard);
        }
    }
    layout::Rect {
        x: layout.viewport_width * 0.5,
        y: layout.viewport_height * 0.5,
        width: 0.0,
        height: 0.0,
    }
}

#[cfg(test)]
mod tests {
    use crate::BoardView;
    use crate::layout;
    use crate::testing;

    use super::hovered_rect;

    #[test]
    fn test_usage() {
        let mut host = testing::engine_for_preview(testing::PreviewBoardState::BusyBoard);
        let board = host.snapshot(0);
        let layout = layout::BoardLayout::from_viewport(800.0, 1280.0);
        let own = board.players.first().expect("two players");
        let creature = own
            .battlefield
            .iter()
            .find(|card| card.name() == "Grizzly Bears")
            .expect("own creature");
        let rect = hovered_rect(&board, &layout, creature);
        assert!(rect.width > 0.0 && rect.height > 0.0);
        assert!(rect.x >= 0.0 && rect.x + rect.width <= 800.0);
        let centre = BoardView::hovered_centre(&board, &layout, creature);
        assert!((rect.width.mul_add(0.5, rect.x) - centre.x).abs() < 0.01);
        assert!((rect.height.mul_add(0.5, rect.y) - centre.y).abs() < 0.01);
    }
}
