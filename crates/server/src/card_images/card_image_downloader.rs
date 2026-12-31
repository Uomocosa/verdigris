use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};

use atomic_delegate_macros::atomic_delegates;

use crate::card_images;
use crate::card_images::traits::image_source::ImageSource;

use std::path::Path;

pub struct CardImageDownloader {
    pub(crate) cache_dir: PathBuf,
    pub(crate) source: Arc<dyn ImageSource>,
    pub(crate) sleep: card_images::Sleeper,
    pub(crate) sender: Option<Sender<String>>,
    pub(crate) receiver: Mutex<Option<Receiver<String>>>,
    pub(crate) pending: Arc<Mutex<BTreeSet<String>>>,
}

impl CardImageDownloader {
    pub fn new(
        cache_dir: PathBuf,
        source: Arc<dyn ImageSource>,
        sleep: card_images::Sleeper,
    ) -> Self {
        let (sender, receiver) = std::sync::mpsc::channel::<String>();
        Self {
            cache_dir,
            source,
            sleep,
            sender: Some(sender),
            receiver: Mutex::new(Some(receiver)),
            pending: Arc::new(Mutex::new(BTreeSet::new())),
        }
    }
}

impl From<PathBuf> for CardImageDownloader {
    fn from(cache_dir: PathBuf) -> Self {
        let source: Arc<dyn ImageSource> = match card_images::ScryfallImageSource::try_new() {
            Some(source) => Arc::new(source),
            None => Arc::new(|_name: &str| Err(card_images::ImageFetchError::Unavailable)),
        };
        Self::new(cache_dir, source, Arc::new(std::thread::sleep))
    }
}

#[rustfmt::skip]
impl CardImageDownloader {
    #[must_use] pub fn is_queued(&self, name: &str) -> bool { self.pending.lock().is_ok_and(|pending| pending.contains(name)) }
}

#[atomic_delegates]
impl CardImageDownloader {
    pub fn start(&self) {}

    pub fn queue(&self, name: &str) {}

    pub fn download_card(
        cache_dir: &Path,
        source: &dyn ImageSource,
        sleep: &card_images::Sleeper,
        manifest: &mut card_images::CardImageManifest,
        name: &str,
    ) -> card_images::CardDownloadOutcome {
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::card_images;
    use crate::card_images::traits::image_source::ImageSource;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let source: Arc<dyn ImageSource> = Arc::new(|name: &str| {
            Ok(card_images::FetchedCardImage {
                id: name.to_owned(),
                artist: None,
                printed: None,
                art_crop: Vec::new(),
            })
        });
        let downloader = card_images::CardImageDownloader::new(
            dir.path().to_path_buf(),
            source,
            Arc::new(|_| {}),
        );
        assert_eq!(downloader.cache_dir, dir.path());
        assert!(!downloader.is_queued("Grizzly Bears"));
    }
}
