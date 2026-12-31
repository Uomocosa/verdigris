use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::RenderImage;
use image::Frame;
use mirrorworks::EmbeddedFiles;
use smallvec::smallvec;

pub fn table_image(path: &Path) -> Option<Arc<RenderImage>> {
    thread_local! {
        static TABLE_CACHE: RefCell<HashMap<PathBuf, Arc<RenderImage>>> =
            RefCell::new(HashMap::new());
    }
    if let Some(cached) = TABLE_CACHE.with(|cache| cache.borrow().get(path).cloned()) {
        return Some(cached);
    }
    let bytes = EmbeddedFiles::read(path)?;
    let mut picture = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let (pixels, _) = picture.as_chunks_mut::<4>();
    for pixel in pixels {
        pixel.swap(0, 2);
    }
    let image = Arc::new(RenderImage::new(smallvec![Frame::new(picture)]));
    TABLE_CACHE.with(|cache| {
        let _ = cache.borrow_mut().insert(path.to_path_buf(), Arc::clone(&image));
    });
    Some(image)
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;
    use std::time::Instant;

    use super::table_image;

    #[test]
    fn test_usage() {
        let path = Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/table/table-landscape.jpg"
        ));
        let started = Instant::now();
        let first = table_image(path).expect("landscape table picture");
        let first_elapsed = started.elapsed();
        let size = first.size(0);
        assert_eq!(size.width.0, 2560);
        assert_eq!(size.height.0, 1600);
        let started = Instant::now();
        let second = table_image(path).expect("cached landscape table picture");
        let second_elapsed = started.elapsed();
        assert!(Arc::ptr_eq(&first, &second));
        assert!(second_elapsed < first_elapsed);
        assert!(table_image(Path::new("/nonexistent/table-landscape.jpg")).is_none());
        let _ = first_elapsed;
    }

    #[test]
    fn broken_table_file_has_no_picture() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("table-landscape.jpg");
        std::fs::write(&path, b"not a jpeg").expect("broken table file");
        assert!(table_image(&path).is_none());
    }
}
