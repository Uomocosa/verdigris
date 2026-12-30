use crate::text_box;
use crate::text_box::{ParagraphPieces, Piece, TextBox};
use crate::{Change, Pictures};

pub fn pieces_of_text(
    text: &str,
    is_flavor: bool,
    change: Change,
    pictures: &Pictures,
    options: &usvg::Options,
) -> ParagraphPieces {
    let converted = TextBox::typographic(text);
    let space_normal = TextBox::space_width(false, options);
    let space_italic = TextBox::space_width(true, options);
    let mut hard_lines = Vec::new();
    for hard in converted.split('\n') {
        let (cleaned, upright) = if is_flavor {
            TextBox::flavor_cleaned(hard)
        } else {
            (hard.to_owned(), Vec::new())
        };
        let words = TextBox::words_of(&cleaned);
        let mut pieces: Vec<Piece> = Vec::new();
        let mut depth = 0_usize;
        for (word_start, word) in words {
            let word_end = word_start.saturating_add(word.len());
            let flavor_italic =
                is_flavor && !upright.iter().any(|(from, to)| word_start < *to && *from < word_end);
            let mut first_in_word = true;
            for (is_symbol, piece_text) in TextBox::pieces_of(&word) {
                let mut subs: Vec<(String, bool, bool)> = Vec::new();
                if is_symbol && pictures.symbol_svg(&piece_text).is_some() {
                    subs.push((piece_text, true, false));
                } else if is_symbol {
                    let as_text = format!("{{{piece_text}}}");
                    subs.push((
                        as_text,
                        false,
                        if is_flavor { flavor_italic } else { depth > 0 },
                    ));
                } else if is_flavor {
                    subs.push((piece_text, false, flavor_italic));
                } else {
                    let mut current_piece = String::new();
                    let mut current_italic = false;
                    for character in piece_text.chars() {
                        let italic = if character == '(' {
                            depth = depth.saturating_add(1);
                            true
                        } else if character == ')' {
                            let was_inside = depth > 0;
                            depth = depth.saturating_sub(1);
                            was_inside
                        } else {
                            depth > 0
                        };
                        if !current_piece.is_empty() && current_italic != italic {
                            subs.push((std::mem::take(&mut current_piece), false, current_italic));
                        }
                        current_italic = italic;
                        current_piece.push(character);
                    }
                    if !current_piece.is_empty() {
                        subs.push((current_piece, false, current_italic));
                    }
                }
                for (sub_text, sub_is_symbol, sub_italic) in subs {
                    let width = TextBox::piece_width(&sub_text, sub_is_symbol, sub_italic, options);
                    let italic_space = sub_italic || (sub_is_symbol && is_flavor && flavor_italic);
                    let width_before = if first_in_word {
                        if pieces.is_empty() {
                            0.0
                        } else if italic_space {
                            space_italic
                        } else {
                            space_normal
                        }
                    } else if sub_is_symbol && pieces.last().is_some_and(|piece| piece.is_symbol) {
                        text_box::constants::SYMBOL_GAP_RATIO * text_box::constants::TEXT_SIZE
                    } else {
                        0.0
                    };
                    pieces.push(Piece {
                        text: sub_text,
                        is_symbol: sub_is_symbol,
                        is_italic: sub_italic,
                        width,
                        width_before,
                    });
                    first_in_word = false;
                }
            }
        }
        hard_lines.push(pieces);
    }
    ParagraphPieces {
        hard_lines,
        change,
        is_flavor,
    }
}

// no test_usage necessary
