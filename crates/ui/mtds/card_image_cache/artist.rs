use mirrorworks::EmbeddedFiles;

use crate::cards;

pub fn artist(cache: &cards::CardImageCache, name: &str) -> Option<String> {
    let snake_name = name.to_lowercase().replace(' ', "_");
    let committed = cache.committed_dir.join(format!("{snake_name}__art_crop.jpg"));
    if EmbeddedFiles::exists(&committed) {
        return None;
    }
    let manifest = cache.manifest.read().ok()?;
    manifest.artist_for(name)
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, RwLock};

    use crate::cards::{self, CardImageCache};

    use super::artist;

    #[test]
    fn test_usage() {
        let mut manifest = cards::CardImageManifest::default();
        let image = cards::FetchedCardImage {
            id: "unknown-id".to_owned(),
            artist: Some("D. J. Cleland-Hura".to_owned()),
            printed: None,
            art_crop: Vec::new(),
        };
        manifest.record_fetch("Unknown Card", &image, 0);
        manifest.record_fetch("Grizzly Bears", &image, 0);
        let cache = CardImageCache {
            manifest: Arc::new(RwLock::new(manifest)),
            ..CardImageCache::offline()
        };
        assert_eq!(
            artist(&cache, "Unknown Card").as_deref(),
            Some("D. J. Cleland-Hura")
        );
        assert_eq!(artist(&cache, "Grizzly Bears"), None);
        assert_eq!(artist(&CardImageCache::offline(), "Unknown Card"), None);
    }
}
