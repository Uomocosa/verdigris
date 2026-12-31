use verdigris_server::PlayerView;

use crate::layout;
use crate::{BoardLayout, CardView, View};

pub fn battlefield_rects(
    board: &View,
    layout: &BoardLayout,
    player: &PlayerView,
    is_opponent: bool,
    lifted: &[u64],
) -> Vec<(CardView, layout::Rect)> {
    let _ = board;
    let mut placed: Vec<(CardView, layout::Rect)> = Vec::new();
    for (row, slots) in layout.rows(&player.battlefield) {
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
                layout::FieldSlot::Single(card) => (card, 1),
                layout::FieldSlot::Group { top, count } => (top, *count),
            };
            let (back_width, _) = layout.field_card_size(layout::FieldRow::Lands);
            let unit = card_width / back_width;
            let (base_width, base_height) = if top.is_tapped() {
                let radians = layout::TAPPED_CARD_DEG.to_radians();
                (
                    card_width.mul_add(radians.cos(), card_height * radians.sin()),
                    card_width.mul_add(radians.sin(), card_height * radians.cos()),
                )
            } else {
                (card_width, card_height)
            };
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
            let lift_amount = match layout.orientation {
                layout::Orientation::Landscape => layout::LANDSCAPE_ATTACKER_LIFT,
                layout::Orientation::Portrait => layout::ATTACKER_LIFT,
            };
            let lift = if lifted.contains(&top.id) {
                lift_amount * layout.scale * if is_opponent { 1.0 } else { -1.0 }
            } else {
                0.0
            };
            placed.push((
                top.clone(),
                layout::Rect {
                    x: box_width.mul_add(-0.5, centre_x),
                    y: box_height.mul_add(-0.5, centre_y + lift),
                    width: box_width,
                    height: box_height,
                },
            ));
            cursor += box_width + gap;
        }
    }
    placed
}

// no test_usage necessary
