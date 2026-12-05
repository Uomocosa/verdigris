use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};

use atomic_delegate_macros::atomic_delegates;
use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender};
use gpui::Global;

use crate::cards;
use crate::settings;

mod image_cache_types {
    use derive_more::Deref;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum CardImageKind {
        Normal,
        ArtCrop,
    }

    #[derive(Clone, Debug, Deref, PartialEq, Eq)]
    pub struct CardImageRequest(pub String);

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct ImageReady {
        pub name: String,
        pub kind: CardImageKind,
    }
}

pub use image_cache_types::{CardImageKind, CardImageRequest, ImageReady};

#[derive(Clone)]
pub struct CardImageCache {
    pub(crate) committed_dir: PathBuf,
    pub(crate) cache_dir: Option<PathBuf>,
    pub(crate) manifest: Arc<RwLock<cards::CardImageManifest>>,
    pub(crate) requests: Option<UnboundedSender<CardImageRequest>>,
    pub(crate) ready: Arc<Mutex<Vec<UnboundedSender<ImageReady>>>>,
    pub(crate) download: settings::DownloadMode,
}

impl Default for CardImageCache {
    fn default() -> Self {
        Self::offline()
    }
}

impl CardImageCache {
    #[must_use]
    pub fn offline() -> Self {
        Self {
            committed_dir: PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/cards")),
            cache_dir: None,
            manifest: Arc::new(RwLock::new(cards::CardImageManifest::default())),
            requests: None,
            ready: Arc::new(Mutex::new(Vec::new())),
            download: settings::DownloadMode::default(),
        }
    }
}

#[atomic_delegates]
impl CardImageCache {
    #[must_use]
    pub fn from_environment(download: settings::DownloadMode) -> Option<Self> {}
}

impl Global for CardImageCache {}

#[atomic_delegates]
impl CardImageCache {
    #[must_use]
    pub fn path_for(&self, name: &str, kind: CardImageKind) -> PathBuf {}

    pub fn request(&self, name: &str) {}

    pub fn prefetch(&self, names: &[String]) {}

    pub fn subscribe(&self) -> UnboundedReceiver<ImageReady> {}

    #[must_use]
    pub fn artist(&self, name: &str) -> Option<String> {}

    pub fn apply_ready(&self, ready: ImageReady) {}
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::cards::{CardImageCache, CardImageKind};
    use crate::settings;

    #[test]
    fn test_usage() {
        let cache = CardImageCache::offline();
        assert_eq!(
            cache.path_for("Grizzly Bears", CardImageKind::Normal),
            PathBuf::from(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/cards/grizzly_bears__normal.jpg"
            ))
        );
        assert!(cache.cache_dir.is_none());
        assert!(cache.requests.is_none());
        assert_eq!(cache.artist("Grizzly Bears"), None);
        assert_eq!(cache.download, settings::DownloadMode::AsIPlay);
    }
}
