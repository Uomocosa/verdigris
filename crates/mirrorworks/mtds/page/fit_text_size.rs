use crate::full;
use crate::{CardFace, Pictures};

pub fn fit_text_size(
    text: &str,
    base_size: f32,
    weight: u16,
    family: &str,
    word_spacing: f32,
    available_width: f32,
    pictures: &Pictures,
) -> f32 {
    if available_width <= 0.0 || text.is_empty() {
        return base_size;
    }
    let spaces = f32::from(u16::try_from(text.matches(' ').count()).unwrap_or(u16::MAX));
    let options = CardFace::svg_options(pictures, None);
    let mut size = base_size;
    for _ in 0..8 {
        let Some((width, _height)) = CardFace::measure_text(text, size, weight, family, &options)
        else {
            return size;
        };
        let spacing = spaces * word_spacing * (size / base_size);
        let total = width + spacing;
        if total <= available_width {
            return size;
        }
        size *= available_width / total;
        if size < full::constants::BAR_TEXT_MIN_SIZE {
            return full::constants::BAR_TEXT_MIN_SIZE;
        }
    }
    size
}

// no test_usage necessary
