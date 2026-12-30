use crate::text_box;

pub fn wrapped_rows(
    pieces: &[text_box::Piece],
    size: f32,
    inner_width: f32,
) -> Vec<Vec<text_box::Piece>> {
    let scale = size / text_box::constants::TEXT_SIZE;
    let mut rows = Vec::new();
    let mut row: Vec<text_box::Piece> = Vec::new();
    let mut row_width = 0.0_f32;
    for piece in pieces {
        let width_before = if row.is_empty() {
            0.0
        } else {
            piece.width_before * scale
        };
        let width = piece.width * scale;
        if !row.is_empty() && row_width + width_before + width > inner_width {
            rows.push(std::mem::take(&mut row));
            row_width = 0.0;
            row.push(piece.clone());
            row_width += width;
            continue;
        }
        row_width += width_before + width;
        row.push(piece.clone());
    }
    if !row.is_empty() {
        rows.push(row);
    }
    rows
}

// no test_usage necessary
