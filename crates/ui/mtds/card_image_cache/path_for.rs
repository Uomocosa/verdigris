use std::path::PathBuf;

use crate::cards::{CardImageCache, CardImageKind};

pub fn path_for(cache: &CardImageCache, name: &str, kind: CardImageKind) -> PathBuf {
    let snake_name = name.to_lowercase().replace(' ', "_");
    let file_name = match kind {
        CardImageKind::Normal => format!("{snake_name}__normal.jpg"),
        CardImageKind::ArtCrop => format!("{snake_name}__art_crop.jpg"),
    };
    cache.committed_dir.join(file_name)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::cards::{CardImageCache, CardImageKind};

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
}
