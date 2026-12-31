use crate::card_images;

pub fn record_fetch(
    manifest: &mut card_images::CardImageManifest,
    name: &str,
    image: &card_images::FetchedCardImage,
    now: u64,
) {
    manifest.names.insert(name.to_owned(), image.id.clone());
    manifest.entries.insert(
        image.id.clone(),
        card_images::ManifestEntry {
            artist: image.artist.clone(),
            printed: image.printed.clone(),
            fetched_at: now,
            negative_until: 0,
            failed_until: 0,
        },
    );
    manifest.negative_names.remove(name);
    manifest.failed_names.remove(name);
}

#[cfg(test)]
mod tests {
    use crate::card_images;

    use super::record_fetch;

    #[test]
    fn test_usage() {
        let image = card_images::FetchedCardImage {
            id: "scryfall-id".to_owned(),
            artist: None,
            printed: None,
            art_crop: Vec::new(),
        };
        let mut manifest = card_images::CardImageManifest::default();
        record_fetch(&mut manifest, "Grizzly Bears", &image, 100);
        assert_eq!(
            manifest.names.get("Grizzly Bears").map(String::as_str),
            Some("scryfall-id")
        );
    }
}
