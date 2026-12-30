use crate::text_box;
use std::collections::HashSet;

use crate::Change;
use crate::text_box::{LaidRow, Piece, Rectangle, RowKind, TextBox};

pub fn append_wrapped(
    rows: &mut Vec<LaidRow>,
    hard_lines: &[Vec<Piece>],
    kind: RowKind,
    change: Change,
    top: &mut f32,
    hard_line: &mut usize,
    size: f32,
    rectangle: Rectangle,
    narrow: &HashSet<usize>,
) {
    let line_height = size * text_box::constants::LINE_HEIGHT_RATIO;
    let full_width =
        rectangle.width - text_box::constants::PADDING_X - text_box::constants::PADDING_X;
    let panel_width =
        (text_box::constants::PT_PANEL_LEFT - rectangle.x - text_box::constants::PADDING_X)
            .max(0.0);
    for hard in hard_lines {
        let width = if narrow.contains(hard_line) {
            panel_width
        } else {
            full_width
        };
        for pieces in TextBox::wrapped_rows(hard, size, width) {
            rows.push(LaidRow {
                pieces,
                kind,
                change,
                top: *top,
                hard_line: *hard_line,
            });
            *top += line_height;
        }
        *hard_line = hard_line.saturating_add(1);
    }
}

// no test_usage necessary
