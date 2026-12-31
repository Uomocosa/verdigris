use std::path::Path;

#[cfg(target_family = "wasm")]
use crate::EmbeddedFiles;

pub fn exists(path: &Path) -> bool {
    #[cfg(not(target_family = "wasm"))]
    let found = path.exists();
    #[cfg(target_family = "wasm")]
    let found = EmbeddedFiles::embedded(path).is_some();
    found
}

// no test_usage necessary
