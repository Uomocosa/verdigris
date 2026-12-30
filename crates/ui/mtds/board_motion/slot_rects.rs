use crate::CardSnapshot;
use crate::layout;

pub fn slot_rects(
    layout: &layout::BoardLayout,
    top: &CardSnapshot,
    count: usize,
    card_width: f32,
    card_height: f32,
    cursor: f32,
    centre_y: f32,
) -> (Vec<layout::Rect>, f32) {
    let (base_width, base_height) = if top.is_tapped() {
        let radians = layout::TAPPED_CARD_DEG.to_radians();
        (
            card_width.mul_add(radians.cos(), card_height * radians.sin()),
            card_width.mul_add(radians.sin(), card_height * radians.cos()),
        )
    } else {
        (card_width, card_height)
    };
    let (back_width, _) = layout.field_card_size(layout::FieldRow::Lands);
    let unit = card_width / back_width;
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
    let box_width = f32::mul_add(extra_x * unit, 1.0, base_width);
    let box_height = f32::mul_add(extra_y * unit, 1.0, base_height);
    let box_x = cursor;
    let box_y = box_height.mul_add(-0.5, centre_y);
    let horizontal_step = if count == 2 {
        layout::LAND_PAIR_STEP_X
    } else {
        layout::LAND_PILE_STEP_X
    };
    let vertical_step = if count == 2 {
        0.0
    } else {
        layout::LAND_PILE_STEP_Y
    };
    let front_top = vertical_step * steps * unit;
    let mut rects = Vec::new();
    for index in 0..count.max(1) {
        let behind = f32::from(u16::try_from(index).unwrap_or(u16::MAX));
        let left = horizontal_step * behind * unit;
        let face_top = f32::mul_add(vertical_step * behind, -unit, front_top);
        let rect = if count <= 1 {
            layout::Rect {
                x: (box_width - card_width).mul_add(0.5, box_x),
                y: (box_height - card_height).mul_add(0.5, box_y),
                width: card_width,
                height: card_height,
            }
        } else {
            layout::Rect {
                x: box_x + left,
                y: box_y + face_top,
                width: card_width,
                height: card_height,
            }
        };
        rects.push(rect);
    }
    (rects, box_width)
}

// no test_usage necessary
