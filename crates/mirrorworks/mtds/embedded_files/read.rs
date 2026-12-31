use std::path::Path;

#[cfg(target_family = "wasm")]
use crate::EmbeddedFiles;

pub fn read(path: &Path) -> Option<Vec<u8>> {
    #[cfg(not(target_family = "wasm"))]
    let bytes = std::fs::read(path).ok();
    #[cfg(target_family = "wasm")]
    let bytes = EmbeddedFiles::embedded(path).map(<[u8]>::to_vec);
    bytes
}

// no test_usage necessary
