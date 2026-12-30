use crate::cards::{self, CardImageCache, ImageReady};

pub fn apply_ready(cache: &CardImageCache, _ready: ImageReady) {
    let Some(dir) = &cache.cache_dir else {
        return;
    };
    let updated = cards::CardImageManifest::from(dir.as_path());
    if let Ok(mut manifest) = cache.manifest.write() {
        *manifest = updated;
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, RwLock};

    use crate::cards::{self, CardImageCache, CardImageKind, ImageReady};

    use super::apply_ready;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let image = cards::FetchedCardImage {
            id: "unknown-id".to_owned(),
            artist: Some("D. J. Cleland-Hura".to_owned()),
            printed: None,
            normal: Vec::new(),
            art_crop: Vec::new(),
        };
        let mut saved = cards::CardImageManifest::default();
        saved.record_fetch("Unknown Card", &image, 0);
        saved.save(dir.path());
        let cache = CardImageCache {
            cache_dir: Some(dir.path().to_path_buf()),
            manifest: Arc::new(RwLock::new(cards::CardImageManifest::default())),
            ..CardImageCache::offline()
        };
        assert_eq!(cache.artist("Unknown Card"), None);
        apply_ready(
            &cache,
            ImageReady {
                name: "Unknown Card".to_owned(),
                kind: CardImageKind::Normal,
            },
        );
        assert_eq!(
            cache.artist("Unknown Card").as_deref(),
            Some("D. J. Cleland-Hura")
        );
    }
}
