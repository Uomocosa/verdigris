use std::fmt::Write as _;

use crate::CardFace;
use crate::full;

pub fn credits_svg(face: &CardFace) -> String {
    let Some(credits) = &face.credits else {
        return String::new();
    };
    let mut out = String::new();
    let number = if credits.collector_number.is_empty() {
        credits.rarity.map_or_else(String::new, |rarity| rarity.to_string())
    } else if let Some(rarity) = credits.rarity {
        format!("{rarity} {}", credits.collector_number)
    } else {
        credits.collector_number.clone()
    };
    let mut lines: Vec<String> = Vec::new();
    if !number.is_empty() {
        lines.push(CardFace::escape_text(&number));
    }
    let mut second = String::new();
    if !credits.set_code.is_empty() {
        let _ = write!(
            second,
            "{} \u{2022} EN",
            CardFace::escape_text(&credits.set_code.to_uppercase())
        );
    }
    if !credits.artist.is_empty() {
        let space = if second.is_empty() { "" } else { " " };
        let _ = write!(
            second,
            "<tspan font-family=\"Alegreya\" font-size=\"19\" font-weight=\"700\" font-variation-settings=\"'wght' 700\" letter-spacing=\"0\">{space}{}</tspan>",
            CardFace::escape_text(&credits.artist)
        );
    }
    if !second.is_empty() {
        lines.push(second);
    }
    if !lines.is_empty() {
        let first = lines.first().cloned().unwrap_or_default();
        let rest = lines.get(1).map_or_else(String::new, |second| {
            format!("<tspan dy=\"19\">{second}</tspan>")
        });
        let _ = write!(
            out,
            "<text x=\"{}\" y=\"{}\" font-family=\"Inter\" font-size=\"{}\" font-weight=\"600\" font-variation-settings=\"'wght' 600\" fill=\"#ffffff\" letter-spacing=\"1.2\">{first}{rest}</text>",
            full::constants::CREDITS_X,
            full::constants::CREDITS_Y + full::constants::CREDITS_TEXT_SIZE,
            full::constants::CREDITS_TEXT_SIZE,
        );
    }
    if credits.year > 0 {
        let _ = write!(
            out,
            "<text x=\"693\" y=\"{}\" text-anchor=\"end\" font-family=\"STIX Two Text\" font-size=\"{}\" font-weight=\"500\" font-variation-settings=\"'wght' 500\" fill=\"#ffffff\">\u{2122} &amp; \u{a9} {} Wizards of the Coast</text>",
            full::constants::CREDITS_COPYRIGHT_Y + full::constants::COPYRIGHT_TEXT_SIZE,
            full::constants::COPYRIGHT_TEXT_SIZE,
            credits.year
        );
    }
    out
}

// no test_usage necessary
