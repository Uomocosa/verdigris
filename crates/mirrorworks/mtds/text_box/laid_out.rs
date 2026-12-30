use crate::Change;
use crate::text_box;
use std::collections::HashSet;

use crate::text_box::{LaidRow, Layout, ParagraphPieces, Piece, Rectangle, RowKind, TextBox};

pub fn laid_out(
    paragraphs: &[ParagraphPieces],
    flavor: Option<&Vec<Vec<Piece>>>,
    size: f32,
    rectangle: Rectangle,
) -> Layout {
    let scale = size / text_box::constants::TEXT_SIZE;
    let line_height = size * text_box::constants::LINE_HEIGHT_RATIO;
    let available =
        rectangle.height - text_box::constants::PADDING_TOP - text_box::constants::PADDING_BOTTOM;
    let mut narrow: HashSet<usize> = HashSet::new();
    let mut layout = Layout {
        rows: Vec::new(),
        height: 0.0,
        shift: text_box::constants::PADDING_TOP,
        under_panel: false,
        centred: false,
    };
    for _pass in 0..4 {
        let mut rows: Vec<LaidRow> = Vec::new();
        let mut y = 0.0_f32;
        let mut hard_line = 0_usize;
        let mut seen_content = false;
        let mut paragraph_rows: Vec<usize> = Vec::new();
        for paragraph in paragraphs {
            let has_pieces = paragraph.hard_lines.iter().any(|hard| !hard.is_empty());
            if has_pieces && seen_content {
                y = text_box::constants::PARAGRAPH_GAP.mul_add(scale, y);
            }
            let rows_before = rows.len();
            TextBox::append_wrapped(
                &mut rows,
                &paragraph.hard_lines,
                RowKind::Rules,
                paragraph.change,
                &mut y,
                &mut hard_line,
                size,
                rectangle,
                &narrow,
            );
            paragraph_rows.push(rows.len().saturating_sub(rows_before));
            if has_pieces {
                seen_content = true;
            }
        }
        if let Some(flavor_lines) = flavor
            && flavor_lines.iter().any(|line| !line.is_empty())
        {
            if seen_content {
                y = text_box::constants::FLAVOR_LINE_ABOVE.mul_add(scale, y);
                rows.push(LaidRow {
                    pieces: Vec::new(),
                    kind: RowKind::FlavorLine,
                    change: Change::Printed,
                    top: y,
                    hard_line,
                });
                y = text_box::constants::FLAVOR_LINE_BELOW.mul_add(
                    scale,
                    text_box::constants::FLAVOR_LINE_HEIGHT.mul_add(scale, y),
                );
            }
            TextBox::append_wrapped(
                &mut rows,
                flavor_lines,
                RowKind::Flavor,
                Change::Printed,
                &mut y,
                &mut hard_line,
                size,
                rectangle,
                &narrow,
            );
        }
        let flavour_shown = rows.iter().any(|row| row.kind == RowKind::Flavor);
        let rules_rows: Vec<&LaidRow> =
            rows.iter().filter(|row| row.kind == RowKind::Rules).collect();
        let one_row = rules_rows.len() == 1;
        let two_keyword_rows = rules_rows.len() == 2
            && paragraph_rows.iter().copied().filter(|count| *count > 0).eq([1, 1])
            && rules_rows
                .iter()
                .all(|row| !row.pieces.last().is_some_and(|piece| piece.text.ends_with('.')));
        let centred = !flavour_shown && (one_row || two_keyword_rows);
        let shift = (available - y).max(0.0).mul_add(0.5, text_box::constants::PADDING_TOP);
        let newly_narrow = TextBox::panel_hard_lines(&rows, rectangle, scale, shift, line_height);
        layout = Layout {
            rows,
            height: y,
            shift,
            under_panel: !newly_narrow.is_empty(),
            centred,
        };
        if newly_narrow.iter().all(|index| narrow.contains(index)) {
            break;
        }
        narrow.extend(newly_narrow);
    }
    layout
}

// no test_usage necessary
