use crate::layout;
use crate::{BoardSnapshot, CardSnapshot};

pub fn hovered_centre(
    board: &BoardSnapshot,
    layout: &layout::BoardLayout,
    card: &CardSnapshot,
) -> layout::Point {
    for (side, player) in board.players.iter().enumerate() {
        let is_opponent = side == 1;
        for (row, slots) in layout.rows(&player.battlefield) {
            let widths: Vec<f32> =
                slots.iter().map(|slot| layout.slot_design_width(row, slot)).collect();
            let (factor, gap, first_left) = layout.row_layout(row, is_opponent, &widths);
            let (_row_width, row_height) = layout.field_card_size(row);
            let centre_y =
                (row_height * layout.scale).mul_add(0.5, layout.row_top_y(row, is_opponent));
            let mut cursor = first_left;
            for slot in &slots {
                let top = match slot {
                    layout::FieldSlot::Single(top) | layout::FieldSlot::Group { top, .. } => top,
                };
                let box_width = layout.slot_design_width(row, slot) * factor * layout.scale;
                if top.entity == card.entity {
                    return layout::Point {
                        x: box_width.mul_add(0.5, cursor),
                        y: centre_y,
                    };
                }
                cursor += box_width + gap;
            }
        }
        if let Some(index) = player.hand.iter().position(|hand| hand.entity == card.entity) {
            let rect = if is_opponent {
                layout.opponent_hand_card_rect(index, player.hand.len())
            } else {
                layout.hand_card_rect(index, player.hand.len())
            };
            return layout::Point {
                x: rect.width.mul_add(0.5, rect.x),
                y: rect.height.mul_add(0.5, rect.y),
            };
        }
        if player.library.iter().any(|pile| pile.entity == card.entity)
            || player.graveyard.iter().any(|pile| pile.entity == card.entity)
        {
            let graveyard = player.graveyard.iter().any(|pile| pile.entity == card.entity);
            let rect = layout.pile_rect(is_opponent, graveyard);
            return layout::Point {
                x: rect.width.mul_add(0.5, rect.x),
                y: rect.height.mul_add(0.5, rect.y),
            };
        }
    }
    layout::Point {
        x: layout.viewport_width * 0.5,
        y: layout.viewport_height * 0.5,
    }
}

#[cfg(test)]
mod tests {
    use crate::layout;
    use crate::testing;

    use super::hovered_centre;

    #[test]
    fn test_usage() {
        let mut host = testing::engine_for_preview(testing::PreviewBoardState::BusyBoard);
        let board = host.snapshot();
        let layout = layout::BoardLayout::from_viewport(800.0, 1280.0);
        let own = board.players.first().expect("two players");
        let creature = own
            .battlefield
            .iter()
            .find(|card| card.name() == "Grizzly Bears")
            .expect("own creature");
        let centre = hovered_centre(&board, &layout, creature);
        assert_eq!(centre.y, 123.2_f32.mul_add(0.5, 578.0));
        assert!(centre.x > 0.0 && centre.x < 800.0);
    }
}
