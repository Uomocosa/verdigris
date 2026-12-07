use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use image::{RgbaImage, imageops};

use crate::cards;

pub fn display_source(path: &Path, width_px: u32, height_px: u32) -> Option<Arc<RgbaImage>> {
    thread_local! {
        static DISPLAY_CACHE: RefCell<HashMap<(PathBuf, u32, u32), Arc<RgbaImage>>> =
            RefCell::new(HashMap::new());
    }
    if width_px == 0 || height_px == 0 {
        return None;
    }
    let key = (path.to_path_buf(), width_px, height_px);
    if let Some(cached) = DISPLAY_CACHE.with(|cache| cache.borrow().get(&key).cloned()) {
        return Some(cached);
    }
    let source = cards::TiltedImage::decoded_source(path)?;
    let resized = Arc::new(imageops::resize(
        source.as_ref(),
        width_px,
        height_px,
        imageops::FilterType::Triangle,
    ));
    DISPLAY_CACHE.with(|cache| {
        let _ = cache.borrow_mut().insert(key, Arc::clone(&resized));
    });
    Some(resized)
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use super::display_source;

    const GRIZZLY_BEARS_SCAN: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/cards/grizzly_bears__normal.jpg"
    );

    #[test]
    fn test_usage() {
        let source = display_source(Path::new(GRIZZLY_BEARS_SCAN), 146, 204).expect("display size");
        assert_eq!(source.dimensions(), (146, 204));
    }

    #[test]
    fn caches_each_display_size_separately() {
        let first = display_source(Path::new(GRIZZLY_BEARS_SCAN), 146, 204).expect("first size");
        let cached = display_source(Path::new(GRIZZLY_BEARS_SCAN), 146, 204).expect("cached size");
        let other = display_source(Path::new(GRIZZLY_BEARS_SCAN), 292, 408).expect("other size");
        assert!(Arc::ptr_eq(&first, &cached));
        assert!(!Arc::ptr_eq(&first, &other));
    }

    #[test]
    fn zero_sized_boxes_return_none() {
        assert!(display_source(Path::new(GRIZZLY_BEARS_SCAN), 0, 204).is_none());
    }
}
