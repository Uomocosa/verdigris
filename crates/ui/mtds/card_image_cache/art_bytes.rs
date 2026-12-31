use std::sync::Arc;

use crate::cards;

pub fn art_bytes(cache: &cards::CardImageCache, name: &str) -> Option<Arc<Vec<u8>>> {
    let memory = cache.memory_art.read().ok()?;
    memory.get(name).cloned()
}

// no test_usage necessary
