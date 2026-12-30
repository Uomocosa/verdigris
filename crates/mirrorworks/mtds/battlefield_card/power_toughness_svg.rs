use crate::battlefield::constants;
use crate::{CardFace, Change};

pub fn power_toughness_svg(face: &CardFace) -> String {
    face.power_toughness.as_ref().map_or_else(String::new, |pt| {
        let words = CardFace::escape_text(&pt.words);
        let strike = if pt.change == Change::Lost {
            "text-decoration=\"line-through\""
        } else {
            ""
        };
        let x = constants::CARD_WIDTH - 3.0 - constants::PT_WIDTH;
        let y = constants::CARD_HEIGHT - 3.0 - constants::PT_HEIGHT;
        format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"{}\" height=\"{}\" rx=\"6\" fill=\"url(#bar-grad)\" stroke=\"#1b1814\" stroke-width=\"1.5\"/><text x=\"{}\" y=\"{}\" font-family=\"Alegreya\" font-size=\"{}\" font-weight=\"800\" font-variation-settings=\"'wght' 800\" fill=\"{}\" text-anchor=\"middle\" dominant-baseline=\"central\" {strike}>{words}</text>",
            constants::PT_WIDTH,
            constants::PT_HEIGHT,
            constants::PT_WIDTH.mul_add(0.5, x),
            constants::PT_HEIGHT.mul_add(0.5, y),
            constants::PT_TEXT_SIZE,
            CardFace::changed_color(pt.change)
        )
    })
}
