use crate::text_box;
use std::fmt::Write as _;

use crate::text_box::{Rectangle, TextBox};
use crate::{CardFace, Change, Pictures, TextLine};

pub fn paragraph_svg(
    pictures: &Pictures,
    options: &usvg::Options,
    rectangle: Rectangle,
    paragraph: &TextLine,
    is_flavor: bool,
    size: f32,
    inner_width: f32,
    top: f32,
) -> (Vec<String>, f32) {
    let line_height = size * text_box::constants::LINE_HEIGHT_RATIO;
    let mut fragments = Vec::new();
    let mut line_svg = String::new();
    let mut cursor = 0.0_f32;
    let mut y = top;
    let mut has_piece = false;
    for word in paragraph.words.split_whitespace() {
        for (is_symbol, piece) in &TextBox::pieces_of(word) {
            if piece.is_empty() {
                continue;
            }
            let piece_width = TextBox::piece_width(piece, *is_symbol, size, options);
            if has_piece && cursor + piece_width > inner_width {
                fragments.push(std::mem::take(&mut line_svg));
                y += line_height;
                cursor = 0.0;
            }
            let piece_x = rectangle.x + text_box::constants::PADDING_X + cursor;
            let piece_y = rectangle.y + y;
            if *is_symbol {
                line_svg.push_str(&pictures.symbol_markup(
                    piece,
                    piece_x,
                    size.mul_add(0.08, piece_y),
                    size * 0.95,
                ));
            } else {
                let escaped = CardFace::escape_text(piece);
                let fill_color = CardFace::changed_color(paragraph.change);
                let strike = if paragraph.change == Change::Lost {
                    "line-through"
                } else {
                    "none"
                };
                let style = if is_flavor { "italic" } else { "normal" };
                let _ = write!(
                    line_svg,
                    "<text x=\"{piece_x}\" y=\"{}\" font-family=\"STIX Two Text\" font-size=\"{size}\" font-weight=\"450\" font-variation-settings=\"'wght' 450\" font-style=\"{style}\" fill=\"{fill_color}\" text-decoration=\"{strike}\">{escaped}</text>",
                    size.mul_add(0.85, piece_y)
                );
            }
            cursor += piece_width;
            has_piece = true;
        }
        cursor = size.mul_add(0.28, cursor);
    }
    if has_piece {
        fragments.push(line_svg);
        y += line_height;
    }
    y -= top;
    (fragments, y)
}

// no test_usage necessary
