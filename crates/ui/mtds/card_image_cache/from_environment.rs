use std::sync::{Arc, Mutex, RwLock};

use futures::channel::mpsc::unbounded;

use crate::cards;
use crate::settings;

pub fn from_environment(download: settings::DownloadMode) -> Option<cards::CardImageCache> {
    if download == settings::DownloadMode::Never {
        return None;
    }
    let cache_dir = dirs::cache_dir()?.join("verdigris").join("cards");
    let source = cards::ScryfallImageSource::try_new()?;
    let (request_sender, requests) = unbounded();
    let ready = Arc::new(Mutex::new(Vec::new()));
    let worker = cards::CardImageWorker::new(
        cache_dir.clone(),
        Arc::new(source),
        requests,
        Arc::clone(&ready),
        Arc::new(std::thread::sleep),
    );
    cards::CardImageWorker::start(worker);
    let mut cache = cards::CardImageCache::offline();
    cache.cache_dir = Some(cache_dir.clone());
    cache.manifest = Arc::new(RwLock::new(cards::CardImageManifest::from(
        cache_dir.as_path(),
    )));
    cache.requests = Some(request_sender);
    cache.ready = ready;
    cache.download = download;
    Some(cache)
}

// no test_usage necessary
