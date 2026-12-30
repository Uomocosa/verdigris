use crate::battlefield;
use crate::{CardFace, Pictures};

pub fn power_toughness_width(face: &CardFace, pictures: &Pictures) -> f32 {
    let Some(pt) = &face.power_toughness else {
        return 0.0;
    };
    let padding = battlefield::constants::PT_TEXT_PADDING_X * 2.0;
    let estimate = f32::from(u16::try_from(pt.words.chars().count()).unwrap_or(u16::MAX))
        * battlefield::constants::PT_TEXT_SIZE
        * 0.55;
    if estimate + padding <= battlefield::constants::PT_WIDTH {
        return battlefield::constants::PT_WIDTH;
    }
    let options = CardFace::svg_options(pictures, None);
    let text_width = CardFace::measure_text(
        &pt.words,
        battlefield::constants::PT_TEXT_SIZE,
        800,
        "Alegreya",
        &options,
    )
    .map_or(estimate, |(width, _height)| width);
    battlefield::constants::PT_WIDTH.max(text_width + padding)
}

// no test_usage necessary
