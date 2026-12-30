use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use crate::CardFace;
use crate::text_box;

pub fn piece_width(piece: &str, is_symbol: bool, is_italic: bool, options: &usvg::Options) -> f32 {
    static CACHE: OnceLock<Mutex<HashMap<(String, bool), f32>>> = OnceLock::new();
    if is_symbol {
        return text_box::constants::SYMBOL_SIZE_RATIO * text_box::constants::TEXT_SIZE;
    }
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let key = (piece.to_owned(), is_italic);
    if let Ok(guard) = cache.lock()
        && let Some(width) = guard.get(&key)
    {
        return *width;
    }
    let style = if is_italic { "italic" } else { "normal" };
    let width = CardFace::measure_styled_text(
        piece,
        text_box::constants::TEXT_SIZE,
        450,
        "STIX Two Text",
        style,
        text_box::constants::LETTER_SPACING,
        options,
    )
    .map_or_else(
        || {
            f32::from(u16::try_from(piece.chars().count()).unwrap_or(u16::MAX))
                * text_box::constants::TEXT_SIZE
                * 0.5
        },
        |(measured_width, _height)| measured_width,
    );
    if let Ok(mut guard) = cache.lock() {
        guard.insert(key, width);
    }
    width
}

// no test_usage necessary
