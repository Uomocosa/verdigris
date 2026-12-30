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
    let first_baseline = full::constants::CREDITS_Y + full::constants::CREDITS_TEXT_SIZE;
    let second_baseline = if number.is_empty() {
        None
    } else {
        let _ = write!(
            out,
            "<text x=\"{}\" y=\"{}\" font-family=\"Inter\" font-size=\"{}\" font-weight=\"600\" font-variation-settings=\"'wght' 600\" fill=\"#ffffff\" letter-spacing=\"1.2\">{}</text>",
            full::constants::CREDITS_X,
            first_baseline,
            full::constants::CREDITS_TEXT_SIZE,
            CardFace::escape_text(&number),
        );
        Some(first_baseline + full::constants::CREDITS_LINE_HEIGHT)
    };
    let has_set = !credits.set_code.is_empty();
    let has_artist = !credits.artist.is_empty();
    if has_set || has_artist {
        let prefix = if has_set {
            format!(
                "{} \u{2022} EN",
                CardFace::escape_text(&credits.set_code.to_uppercase())
            )
        } else {
            String::new()
        };
        let artist = if has_artist {
            let gap = if has_set {
                full::constants::CREDITS_ARTIST_GAP
            } else {
                0.0
            };
            format!(
                "<tspan dx=\"{gap}\" font-family=\"Alegreya\" font-size=\"19\" font-weight=\"700\" font-variation-settings=\"'wght' 700\" font-variant=\"small-caps\" letter-spacing=\"0\">{}</tspan>",
                CardFace::escape_text(&credits.artist)
            )
        } else {
            String::new()
        };
        let _ = write!(
            out,
            "<text x=\"{}\" y=\"{}\" font-family=\"Inter\" font-size=\"{}\" font-weight=\"600\" font-variation-settings=\"'wght' 600\" fill=\"#ffffff\" letter-spacing=\"1.2\">{prefix}{artist}</text>",
            full::constants::CREDITS_X,
            second_baseline.unwrap_or(first_baseline),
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
