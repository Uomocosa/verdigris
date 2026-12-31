use serde_json::Value;

use crate::card_images;

#[cfg(not(target_family = "wasm"))]
pub fn printed_from(metadata: &Value) -> card_images::PrintedCard {
    let face = metadata.get("card_faces").and_then(|faces| faces.get(0));
    let text = |key: &str| {
        metadata
            .get(key)
            .or_else(|| face.and_then(|card_face| card_face.get(key)))
            .and_then(Value::as_str)
    };
    let flavor = text("flavor_text").filter(|flavor| !flavor.is_empty());
    card_images::PrintedCard {
        oracle_text: text("oracle_text").unwrap_or_default().to_owned(),
        flavor_text: flavor.map(str::to_owned),
        collector_number: metadata
            .get("collector_number")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        set_code: metadata.get("set").and_then(Value::as_str).unwrap_or_default().to_owned(),
        rarity: metadata.get("rarity").and_then(Value::as_str).unwrap_or_default().to_owned(),
        artist: text("artist").map(str::to_owned),
        year: metadata
            .get("released_at")
            .and_then(Value::as_str)
            .and_then(|date| date.get(..4))
            .and_then(|year| year.parse().ok())
            .unwrap_or_default(),
        set_symbol_svg: None,
    }
}

#[cfg(target_family = "wasm")]
pub fn printed_from(_metadata: &Value) -> card_images::PrintedCard {
    card_images::PrintedCard {
        oracle_text: String::new(),
        flavor_text: None,
        collector_number: String::new(),
        set_code: String::new(),
        rarity: String::new(),
        artist: None,
        year: 0,
        set_symbol_svg: None,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::card_images;

    use super::printed_from;

    #[test]
    fn test_usage() {
        let metadata = json!({
            "oracle_text": "First line.\nSecond line.",
            "flavor_text": "Tasty.",
            "collector_number": "268",
            "set": "10e",
            "rarity": "rare",
            "artist": "D. J. Cleland-Hura",
            "released_at": "2007-07-13"
        });
        let printed = printed_from(&metadata);
        assert_eq!(printed.oracle_text, "First line.\nSecond line.");
        assert_eq!(printed.flavor_text.as_deref(), Some("Tasty."));
        assert_eq!(printed.collector_number, "268");
        assert_eq!(printed.set_code, "10e");
        assert_eq!(printed.rarity, "rare");
        assert_eq!(printed.artist.as_deref(), Some("D. J. Cleland-Hura"));
        assert_eq!(printed.year, 2007);
        assert_eq!(printed.set_symbol_svg, None);
    }

    #[test]
    fn two_faced_card_takes_the_first_face() {
        let metadata = json!({
            "collector_number": "55",
            "set": "tdmu",
            "released_at": "2022-09-09",
            "card_faces": [
                {
                    "oracle_text": "Front text.",
                    "flavor_text": "Front flavour.",
                    "artist": "Front Artist"
                },
                {
                    "oracle_text": "Back text.",
                    "artist": "Back Artist"
                }
            ]
        });
        let printed = card_images::ScryfallImageSource::printed_from(&metadata);
        assert_eq!(printed.oracle_text, "Front text.");
        assert_eq!(printed.flavor_text.as_deref(), Some("Front flavour."));
        assert_eq!(printed.artist.as_deref(), Some("Front Artist"));
        assert_eq!(printed.year, 2022);
    }

    #[test]
    fn card_without_flavour_or_text() {
        let metadata = json!({
            "collector_number": "301",
            "set": "mdd",
            "rarity": "sparkly",
            "released_at": "2027-04-09"
        });
        let printed = card_images::ScryfallImageSource::printed_from(&metadata);
        assert_eq!(printed.oracle_text, "");
        assert_eq!(printed.flavor_text, None);
        assert_eq!(printed.artist, None);
        assert_eq!(printed.rarity, "sparkly");
    }
}
