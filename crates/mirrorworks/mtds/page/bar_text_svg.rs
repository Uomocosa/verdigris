use crate::full;
use crate::{CardFace, Pictures};

pub fn bar_text_svg(
    words: &str,
    base_size: f32,
    stretch: f32,
    base_spacing: f32,
    available_width: f32,
    centre_y: f32,
    fill: &str,
    strike: &str,
    pictures: &Pictures,
) -> String {
    let char_count = f32::from(u16::try_from(words.chars().count()).unwrap_or(u16::MAX));
    let space_count = f32::from(u16::try_from(words.matches(' ').count()).unwrap_or(u16::MAX));
    let estimate = space_count.mul_add(base_spacing, char_count * base_size * 0.62);
    let size = if estimate <= available_width {
        base_size
    } else {
        full::Page::fit_text_size(
            words,
            base_size,
            700,
            "Alegreya",
            base_spacing,
            available_width,
            pictures,
        )
    };
    let spacing = base_spacing * (size / base_size);
    let x = full::constants::BAR_TEXT_X;
    let baseline = size.mul_add(0.31, centre_y);
    format!(
        "<g transform=\"translate({x} {centre_y}) scale(1 {stretch}) translate({} -{centre_y})\"><text x=\"{x}\" y=\"{baseline}\" font-family=\"Alegreya\" font-size=\"{size}\" font-weight=\"700\" font-variation-settings=\"'wght' 700\" fill=\"{fill}\" text-decoration=\"{strike}\" word-spacing=\"{spacing}\">{}</text></g>",
        -x,
        CardFace::escape_text(words),
    )
}

// no test_usage necessary
