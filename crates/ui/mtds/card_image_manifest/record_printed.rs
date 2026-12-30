use crate::cards;

pub fn record_printed(
    manifest: &mut cards::CardImageManifest,
    name: &str,
    printed: &cards::PrintedCard,
) {
    let Some(id) = manifest.names.get(name).cloned() else {
        return;
    };
    if let Some(entry) = manifest.entries.get_mut(&id) {
        entry.printed = Some(printed.clone());
        if entry.artist.is_none() {
            entry.artist.clone_from(&printed.artist);
        }
    }
    manifest.negative_names.remove(name);
    manifest.failed_names.remove(name);
}

#[cfg(test)]
mod tests {
    use crate::cards::{self, PrintedCard};

    use super::record_printed;

    #[test]
    fn test_usage() {
        let image = cards::FetchedCardImage {
            id: "scryfall-id".to_owned(),
            artist: None,
            printed: None,
            normal: Vec::new(),
            art_crop: Vec::new(),
        };
        let mut manifest = cards::CardImageManifest::default();
        manifest.record_fetch("Grizzly Bears", &image, 100);
        assert_eq!(manifest.printed_for("Grizzly Bears"), None);
        let printed = PrintedCard {
            oracle_text: String::new(),
            flavor_text: None,
            collector_number: "268".to_owned(),
            set_code: "10e".to_owned(),
            rarity: "common".to_owned(),
            artist: Some("D. J. Cleland-Hura".to_owned()),
            year: 2007,
            set_symbol_svg: None,
        };
        record_printed(&mut manifest, "Grizzly Bears", &printed);
        assert_eq!(manifest.printed_for("Grizzly Bears"), Some(printed));
        assert_eq!(
            manifest.artist_for("Grizzly Bears").as_deref(),
            Some("D. J. Cleland-Hura")
        );
    }
}
