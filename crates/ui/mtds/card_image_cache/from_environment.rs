use std::sync::Arc;

use crate::cards;
use crate::settings;

pub fn from_environment(download: settings::DownloadMode) -> Option<cards::CardImageCache> {
    let cache_dir = dirs::cache_dir()?.join("verdigris").join("cards");
    let source = cards::ScryfallImageSource::try_new()?;
    Some(cards::CardImageCache::from_worker_parts(
        download,
        cache_dir.as_path(),
        Arc::new(source),
    ))
}

// no test_usage necessary
