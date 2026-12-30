use crate::CardFace;
use crate::full;

pub fn credits_svg(face: &CardFace) -> String {
    face.credits.as_ref().map_or_else(String::new, |credits| {
        let number = CardFace::escape_text(&credits.collector_number);
        let set_code = CardFace::escape_text(&credits.set_code.to_uppercase());
        let artist = CardFace::escape_text(&credits.artist);
        format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"Inter\" font-size=\"{}\" font-weight=\"600\" font-variation-settings=\"'wght' 600\" fill=\"#ffffff\" letter-spacing=\"1.2\">{number}<tspan dy=\"19\">{set_code} \u{2022} EN</tspan><tspan font-family=\"Alegreya\" font-size=\"19\" font-weight=\"700\" font-variation-settings=\"'wght' 700\" letter-spacing=\"0\"> {artist}</tspan></text><text x=\"693\" y=\"{}\" text-anchor=\"end\" font-family=\"STIX Two Text\" font-size=\"{}\" font-weight=\"500\" font-variation-settings=\"'wght' 500\" fill=\"#ffffff\">\u{2122} &amp; \u{a9} {} Wizards of the Coast</text>",
            full::constants::CREDITS_X,
            full::constants::CREDITS_Y + full::constants::CREDITS_TEXT_SIZE,
            full::constants::CREDITS_TEXT_SIZE,
            full::constants::CREDITS_COPYRIGHT_Y + full::constants::COPYRIGHT_TEXT_SIZE,
            full::constants::COPYRIGHT_TEXT_SIZE,
            credits.year
        )
    })
}

// no test_usage necessary
