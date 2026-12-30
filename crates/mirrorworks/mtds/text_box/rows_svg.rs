use crate::text_box;
use std::fmt::Write as _;

use crate::text_box::{Layout, Rectangle, RowKind};
use crate::{CardFace, Change, Pictures};

pub fn rows_svg(pictures: &Pictures, rectangle: Rectangle, layout: &Layout, size: f32) -> String {
    let scale = size / text_box::constants::TEXT_SIZE;
    let letter_spacing = text_box::constants::LETTER_SPACING * scale;
    let mut out = String::from(
        "<defs><linearGradient id=\"flavor-line-grad\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"0\">\
         <stop offset=\"0\" stop-color=\"#000000\" stop-opacity=\"0\"/>\
         <stop offset=\"0.15\" stop-color=\"#000000\" stop-opacity=\"0.33\"/>\
         <stop offset=\"0.85\" stop-color=\"#000000\" stop-opacity=\"0.33\"/>\
         <stop offset=\"1\" stop-color=\"#000000\" stop-opacity=\"0\"/></linearGradient></defs>",
    );
    let inner_left = rectangle.x + text_box::constants::PADDING_X;
    let inner_width =
        rectangle.width - text_box::constants::PADDING_X - text_box::constants::PADDING_X;
    for row in &layout.rows {
        let row_top = rectangle.y + layout.shift + row.top;
        if row.kind == RowKind::FlavorLine {
            let line_height = text_box::constants::FLAVOR_LINE_HEIGHT * scale;
            let _ = write!(
                out,
                "<rect x=\"{inner_left}\" y=\"{row_top}\" width=\"{inner_width}\" \
                 height=\"{line_height}\" fill=\"url(#flavor-line-grad)\"/>\
                 <rect x=\"{inner_left}\" y=\"{}\" width=\"{inner_width}\" \
                 height=\"{line_height}\" fill=\"#ffffff\" fill-opacity=\"0.6\"/>",
                row_top + line_height
            );
            continue;
        }
        let baseline = size.mul_add(text_box::constants::TEXT_BASELINE_RATIO, row_top);
        let fill = if row.change == Change::Printed {
            text_box::constants::TEXT_INK
        } else {
            CardFace::changed_color(row.change)
        };
        let mut cursor = if layout.centred && row.kind == RowKind::Rules {
            let row_width: f32 = row
                .pieces
                .iter()
                .enumerate()
                .map(|(index, piece)| {
                    if index > 0 {
                        piece.width_before.mul_add(scale, piece.width.mul_add(scale, 0.0))
                    } else {
                        piece.width.mul_add(scale, 0.0)
                    }
                })
                .sum();
            let centre = rectangle.x + rectangle.width.mul_add(0.5, 0.0);
            row_width.mul_add(-0.5, centre)
        } else {
            inner_left
        };
        let row_start = cursor;
        for (index, piece) in row.pieces.iter().enumerate() {
            if index > 0 {
                cursor = piece.width_before.mul_add(scale, cursor);
            }
            if piece.is_symbol {
                let drawn = size * text_box::constants::SYMBOL_SIZE_RATIO;
                let symbol_top = size.mul_add(-text_box::constants::SYMBOL_TOP_RATIO, baseline);
                out.push_str(&pictures.symbol_markup(&piece.text, cursor, symbol_top, drawn));
            } else {
                let escaped = CardFace::escape_text(&piece.text);
                let style = if piece.is_italic { "italic" } else { "normal" };
                let _ = write!(
                    out,
                    "<text x=\"{cursor}\" y=\"{baseline}\" font-family=\"STIX Two Text\" \
                     font-size=\"{size}\" font-weight=\"450\" font-style=\"{style}\" \
                     font-variation-settings=\"'wght' 450\" \
                     letter-spacing=\"{letter_spacing:.2}\" fill=\"{fill}\">{escaped}</text>"
                );
            }
            cursor = piece.width.mul_add(scale, cursor);
        }
        if row.change == Change::Lost && !row.pieces.is_empty() {
            let _ = write!(
                out,
                "<rect x=\"{row_start}\" y=\"{}\" width=\"{}\" height=\"{}\" \
                 fill=\"#b3261e\"/>",
                size.mul_add(-0.3, baseline),
                cursor - row_start,
                (size * 0.05).max(1.0)
            );
        }
    }
    out
}

// no test_usage necessary
