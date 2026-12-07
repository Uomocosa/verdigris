use std::path::PathBuf;

use crate::cards::{CardImageCache, CardImageKind};

pub fn path_for(cache: &CardImageCache, name: &str, kind: CardImageKind) -> PathBuf {
    let snake_name = name.to_lowercase().replace(' ', "_");
    let file_name = match kind {
        CardImageKind::Normal => format!("{snake_name}__normal.jpg"),
        CardImageKind::ArtCrop => format!("{snake_name}__art_crop.jpg"),
    };
    let committed = cache.committed_dir.join(file_name);
    if committed.exists() {
        return committed;
    }
    if let Some(cache_dir) = &cache.cache_dir
        && let Ok(manifest) = cache.manifest.read()
        && let Some(id) = manifest.names.get(name)
    {
        return cache_dir.join(id).join(match kind {
            CardImageKind::Normal => "normal.jpg",
            CardImageKind::ArtCrop => "art_crop.jpg",
        });
    }
    committed
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::{Arc, RwLock};

    use crate::cards::{self, CardImageCache, CardImageKind};

    use super::path_for;

    #[test]
    fn test_usage() {
        let cache = CardImageCache::offline();
        let path = path_for(&cache, "Grizzly Bears", CardImageKind::ArtCrop);
        assert!(path.ends_with("grizzly_bears__art_crop.jpg"));
        assert!(path.exists());
    }

    #[test]
    fn unknown_name_returns_missing_committed_path() {
        let cache = CardImageCache::offline();
        let path = path_for(&cache, "Unknown Card", CardImageKind::ArtCrop);
        assert_eq!(
            path,
            PathBuf::from(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/cards/unknown_card__art_crop.jpg"
            ))
        );
        assert!(!path.exists());
    }

    #[test]
    fn cache_index_supplies_the_scryfall_id() {
        let dir = tempfile::tempdir().unwrap();
        let mut manifest = cards::CardImageManifest::default();
        manifest.names.insert("Unknown Card".to_owned(), "unknown-id".to_owned());
        let mut cache = CardImageCache::offline();
        cache.cache_dir = Some(dir.path().to_path_buf());
        cache.manifest = Arc::new(RwLock::new(manifest));
        let path = path_for(&cache, "Unknown Card", CardImageKind::Normal);
        assert_eq!(path, dir.path().join("unknown-id/normal.jpg"));
    }
}
