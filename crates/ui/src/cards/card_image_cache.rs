use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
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
    pub(crate) memory_art: Arc<RwLock<BTreeMap<String, Arc<Vec<u8>>>>>,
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
            memory_art: Arc::new(RwLock::new(BTreeMap::new())),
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

    #[must_use]
    pub fn from_worker_parts(
        download: settings::DownloadMode,
        cache_dir: &Path,
        source: Arc<dyn verdigris_server::card_images::traits::image_source::ImageSource>,
    ) -> Self {
    }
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

    #[must_use]
    pub fn printed(&self, name: &str) -> Option<cards::PrintedCard> {}

    pub fn apply_ready(&self, ready: ImageReady) {}

    pub fn store_memory(&self, name: &str, art: Arc<Vec<u8>>, printed: Option<cards::PrintedCard>) {
    }

    #[must_use]
    pub fn art_bytes(&self, name: &str) -> Option<Arc<Vec<u8>>> {}

    pub async fn run_browser_requests(
        &self,
        receiver: UnboundedReceiver<CardImageRequest>,
        client: Arc<dyn gpui::http_client::HttpClient>,
        background: gpui::BackgroundExecutor,
    ) {
    }

    pub async fn fetch_memory_card(
        cache: Self,
        client: &Arc<dyn gpui::http_client::HttpClient>,
        source: cards::RemoteImageSource,
        name: String,
        pending: Arc<Mutex<BTreeSet<String>>>,
        finished: Arc<Mutex<BTreeSet<String>>>,
        background: gpui::BackgroundExecutor,
    ) {
    }

    pub fn clear(&self) {}
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::{Arc, RwLock};

    use crate::cards::{CardImageCache, CardImageKind, CardImageManifest};
    use crate::settings;

    #[test]
    fn test_usage() {
        let cache = CardImageCache::offline();
        assert_eq!(
            cache.path_for("Grizzly Bears", CardImageKind::ArtCrop),
            PathBuf::from(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/cards/grizzly_bears__art_crop.jpg"
            ))
        );
        assert!(cache.cache_dir.is_none());
        assert!(cache.requests.is_none());
        assert_eq!(cache.artist("Grizzly Bears"), None);
        assert_eq!(cache.printed("Grizzly Bears").unwrap().set_code, "10e");
        assert_eq!(cache.printed("Unknown Card"), None);
        assert_eq!(cache.download, settings::DownloadMode::AsIPlay);
    }

    #[test]
    fn clear_removes_cached_files_and_the_manifest() {
        let dir = tempfile::tempdir().unwrap();
        let image_dir = dir.path().join("scryfall-id");
        std::fs::create_dir_all(&image_dir).unwrap();
        std::fs::write(image_dir.join("normal.jpg"), b"image").unwrap();
        std::fs::write(dir.path().join("manifest.json"), b"{}").unwrap();
        let mut manifest = CardImageManifest::default();
        manifest.names.insert("Grizzly Bears".to_owned(), "scryfall-id".to_owned());
        let mut cache = CardImageCache::offline();
        cache.cache_dir = Some(dir.path().to_path_buf());
        cache.manifest = Arc::new(RwLock::new(manifest));

        cache.clear();

        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
        assert!(cache.manifest.read().unwrap().names.is_empty());
    }

    #[test]
    fn clear_is_a_no_op_offline() {
        let cache = CardImageCache::offline();
        cache.clear();
        assert!(cache.cache_dir.is_none());
    }
}
