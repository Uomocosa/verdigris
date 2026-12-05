use std::fs;

use crate::cards;

pub fn clear(cache: &cards::CardImageCache) {
    let Some(cache_dir) = &cache.cache_dir else {
        return;
    };
    let _ = fs::remove_dir_all(cache_dir);
    let _ = fs::create_dir_all(cache_dir);
    if let Ok(mut manifest) = cache.manifest.write() {
        *manifest = cards::CardImageManifest::default();
    }
}

// no test_usage necessary
