use crate::CardView;
use crate::layout::{self, BoardLayout, FieldSlot, Rect};

#[must_use]
pub fn board_part_rects(
    layout: &BoardLayout,
    battlefield: &[CardView],
    is_opponent: bool,
) -> Vec<Rect> {
    let mut placed: Vec<Rect> = Vec::new();
    for (row, slots) in layout.rows(battlefield) {
        let widths: Vec<f32> =
            slots.iter().map(|slot| layout.slot_design_width(row, slot)).collect();
        let (factor, gap, first_left) = layout.row_layout(row, is_opponent, &widths);
        let (row_width, row_height) = layout.field_card_size(row);
        let card_width = row_width * factor * layout.scale;
        let card_height = row_height * factor * layout.scale;
        let centre_y = (row_height * layout.scale).mul_add(0.5, layout.row_top_y(row, is_opponent));
        let mut cursor = first_left;
        for slot in &slots {
            let (top, count) = match slot {
                FieldSlot::Single(card) => (card, 1),
                FieldSlot::Group { top, count } => (top, *count),
            };
            let (back_width, _back_height) = layout.field_card_size(layout::FieldRow::Lands);
            let unit = card_width / back_width;
            let base = if top.is_tapped() {
                let radians = layout::TAPPED_CARD_DEG.to_radians();
                (
                    card_width.mul_add(radians.cos(), card_height * radians.sin()),
                    card_width.mul_add(radians.sin(), card_height * radians.cos()),
                )
            } else {
                (card_width, card_height)
            };
            let (base_width, base_height) = base;
            let (box_width, box_height) = if count <= 1 {
                (base_width, base_height)
            } else {
                let steps = f32::from(u16::try_from(count.saturating_sub(1)).unwrap_or(u16::MAX));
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
            let centre_x = box_width.mul_add(0.5, cursor);
            placed.push(Rect {
                x: box_width.mul_add(-0.5, centre_x),
                y: box_height.mul_add(-0.5, centre_y),
                width: box_width,
                height: box_height,
            });
            cursor += box_width + gap;
        }
    }
    let avatar = layout.avatar_rect(is_opponent);
    placed.push(Rect {
        x: avatar.x,
        y: avatar.y,
        width: avatar.width,
        height: layout::LIFE_PLATE_TOP_DESIGN.mul_add(
            layout.scale,
            layout::LIFE_PLATE_HEIGHT_DESIGN * layout.scale,
        ),
    });
    placed.push(layout.pile_rect(is_opponent, false));
    placed.push(layout.pile_rect(is_opponent, true));
    if !is_opponent {
        placed.push(layout.toast_rect());
        placed.push(layout.prompt_rect());
        placed.push(layout.turn_text_rect());
        placed.push(layout.main_button_rect());
        placed.push(layout.pass_button_rect());
        placed.push(layout.attack_button_rect());
    }
    placed
}

#[cfg(test)]
mod tests {
    use super::board_part_rects;
    use crate::View;
    use crate::layout::BoardLayout;
    use crate::testing::{PreviewBoardState, engine_for_preview};

    #[test]
    fn test_usage() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let mut host = engine_for_preview(PreviewBoardState::BusyBoard);
        let board = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let mine = board.players.first().expect("two players");
        let rects = board_part_rects(&layout, &mine.battlefield, false);
        assert_eq!(rects.len(), 17);
    }
}
