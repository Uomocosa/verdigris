use std::path::Path;
use std::sync::{Arc, Mutex, RwLock};

use futures::channel::mpsc::unbounded;

use crate::cards;
use crate::cards::traits::image_source::ImageSource;
use crate::settings;

pub fn from_worker_parts(
    download: settings::DownloadMode,
    cache_dir: &Path,
    source: Arc<dyn ImageSource>,
) -> cards::CardImageCache {
    let (request_sender, requests) = unbounded();
    let ready = Arc::new(Mutex::new(Vec::new()));
    let worker = cards::CardImageWorker::new(
        cache_dir.to_path_buf(),
        source,
        requests,
        Arc::clone(&ready),
        Arc::new(std::thread::sleep),
    );
    cards::CardImageWorker::start(worker);
    let mut cache = cards::CardImageCache::offline();
    cache.cache_dir = Some(cache_dir.to_path_buf());
    cache.manifest = Arc::new(RwLock::new(cards::CardImageManifest::from(cache_dir)));
    cache.requests = Some(request_sender);
    cache.ready = ready;
    cache.download = download;
    cache
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, atomic::AtomicUsize, atomic::Ordering};
    use std::time::{Duration, Instant};

    use crate::cards::FetchedCardImage;
    use crate::cards::traits::image_source::ImageSource;
    use crate::settings::DownloadMode;

    use super::from_worker_parts;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let source: Arc<dyn ImageSource> = Arc::new(|_name: &str| {
            Ok(FetchedCardImage {
                id: "bears-id".to_owned(),
                artist: None,
                printed: None,
                normal: Vec::new(),
                art_crop: Vec::new(),
            })
        });
        let cache = from_worker_parts(DownloadMode::AsIPlay, dir.path(), source);
        assert_eq!(cache.download, DownloadMode::AsIPlay);
        assert!(cache.requests.is_some());
        assert_eq!(cache.cache_dir.as_deref(), Some(dir.path()));
    }

    #[test]
    fn never_mode_still_starts_a_worker_that_resumes_after_the_mode_switches() {
        let dir = tempfile::tempdir().unwrap();
        let fetches = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&fetches);
        let source: Arc<dyn ImageSource> = Arc::new(move |name: &str| {
            counter.fetch_add(1, Ordering::SeqCst);
            Ok(FetchedCardImage {
                id: "bears-id".to_owned(),
                artist: None,
                printed: None,
                normal: name.as_bytes().to_vec(),
                art_crop: Vec::new(),
            })
        });
        let mut cache = from_worker_parts(DownloadMode::Never, dir.path(), source);
        assert_eq!(cache.download, DownloadMode::Never);
        assert!(cache.requests.is_some());

        cache.request("Grizzly Bears");
        std::thread::sleep(Duration::from_millis(150));
        assert_eq!(fetches.load(Ordering::SeqCst), 0);

        cache.download = DownloadMode::AsIPlay;
        cache.request("Grizzly Bears");
        let deadline = Instant::now() + Duration::from_secs(60);
        while fetches.load(Ordering::SeqCst) == 0 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(fetches.load(Ordering::SeqCst), 1);
    }
}
