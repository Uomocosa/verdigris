use crate::battlefield;
use std::fmt::Write as _;

use crate::CardFace;

pub fn counters_svg(face: &CardFace) -> String {
    let mut out = String::new();
    for (index, counter) in face.counters.iter().enumerate() {
        let step = f32::from(u16::try_from(index).unwrap_or(u16::MAX)) * 26.0;
        let cx = battlefield::constants::CARD_WIDTH - 17.0 - step;
        let cy = battlefield::constants::COUNTER_SIZE.mul_add(0.5, 14.0);
        let text = format!("{} \u{d7}{}", counter.label, counter.amount);
        let text_size = if text.chars().count() > 7 {
            8.0
        } else {
            battlefield::constants::COUNTER_TEXT_SIZE
        };
        let escaped = CardFace::escape_text(&text);
        let _ = write!(
            out,
            "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{}\" fill=\"url(#counter-grad)\" stroke=\"{}\" stroke-width=\"1.5\"/><text x=\"{cx}\" y=\"{cy}\" font-family=\"Inter\" font-size=\"{text_size}\" font-weight=\"800\" font-variation-settings=\"'wght' 800\" fill=\"#ffffff\" text-anchor=\"middle\" dominant-baseline=\"central\">{escaped}</text>",
            battlefield::constants::COUNTER_SIZE * 0.5,
            battlefield::constants::COUNTER_BORDER
        );
    }
    out
}

// no test_usage necessary
