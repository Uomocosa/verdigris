use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use crate::CardFace;
use crate::text_box;

pub fn space_width(is_italic: bool, options: &usvg::Options) -> f32 {
    static CACHE: OnceLock<Mutex<HashMap<bool, f32>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock()
        && let Some(width) = guard.get(&is_italic)
    {
        return *width;
    }
    let style = if is_italic { "italic" } else { "normal" };
    let measure = |text: &str| {
        CardFace::measure_styled_text(
            text,
            text_box::constants::TEXT_SIZE,
            450,
            "STIX Two Text",
            style,
            text_box::constants::LETTER_SPACING,
            options,
        )
        .map(|(width, _height)| width)
    };
    let width = match (measure("a a"), measure("aa")) {
        (Some(with_space), Some(without_space)) => (with_space - without_space).max(0.0),
        _ => text_box::constants::TEXT_SIZE * 0.28,
    };
    if let Ok(mut guard) = cache.lock() {
        guard.insert(is_italic, width);
    }
    width
}

// no test_usage necessary
