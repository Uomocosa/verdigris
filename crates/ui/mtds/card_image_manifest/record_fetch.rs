use crate::cards;

pub fn record_fetch(
    manifest: &mut cards::CardImageManifest,
    name: &str,
    image: &cards::FetchedCardImage,
    now: u64,
) {
    manifest.names.insert(name.to_owned(), image.id.clone());
    manifest.entries.insert(
        image.id.clone(),
        cards::ManifestEntry {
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
    use crate::cards;

    use super::record_fetch;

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
        record_fetch(&mut manifest, "Grizzly Bears", &image, 100);
        assert_eq!(
            manifest.names.get("Grizzly Bears").map(String::as_str),
            Some("scryfall-id")
        );
    }
}
