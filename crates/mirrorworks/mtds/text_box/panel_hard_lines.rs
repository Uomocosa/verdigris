use crate::text_box;
use std::collections::HashSet;

use crate::text_box::{LaidRow, Rectangle, RowKind};

pub fn panel_hard_lines(
    rows: &[LaidRow],
    rectangle: Rectangle,
    scale: f32,
    shift: f32,
    line_height: f32,
) -> HashSet<usize> {
    let mut narrow = HashSet::new();
    for row in rows {
        if row.kind == RowKind::FlavorLine {
            continue;
        }
        let bottom = rectangle.y + shift + row.top + line_height;
        if bottom <= text_box::constants::PT_PANEL_TOP {
            continue;
        }
        let mut right = rectangle.x + text_box::constants::PADDING_X;
        for (index, piece) in row.pieces.iter().enumerate() {
            if index > 0 {
                right = piece.width_before.mul_add(scale, right);
            }
            right = piece.width.mul_add(scale, right);
        }
        if right > text_box::constants::PT_PANEL_LEFT {
            narrow.insert(row.hard_line);
        }
    }
    narrow
}

// no test_usage necessary
