use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::RenderImage;
use image::{Frame, imageops};
use smallvec::smallvec;

use crate::cards;

pub fn rotated(path: &Path, degrees: i32) -> Option<Arc<RenderImage>> {
    thread_local! {
        static ROTATED_CACHE: RefCell<HashMap<(PathBuf, i32), Arc<RenderImage>>> =
            RefCell::new(HashMap::new());
    }
    let degrees = degrees.rem_euclid(360);
    let key = (path.to_path_buf(), degrees);
    if let Some(cached) = ROTATED_CACHE.with(|cache| cache.borrow().get(&key).cloned()) {
        return Some(cached);
    }
    let source = image::open(path).ok()?.into_rgba8();
    let whole_degrees = i16::try_from(degrees).unwrap_or(0);
    let rotated = match degrees {
        0 => source,
        90 => imageops::rotate90(&source),
        180 => imageops::rotate180(&source),
        270 => imageops::rotate270(&source),
        _ => cards::TiltedImage::bilinear_rotate(&source, f32::from(whole_degrees)),
    };
    let mut bgra = rotated;
    let (pixels, _) = bgra.as_chunks_mut::<4>();
    for pixel in pixels {
        pixel.swap(0, 2);
    }
    let image = Arc::new(RenderImage::new(smallvec![Frame::new(bgra)]));
    ROTATED_CACHE.with(|cache| {
        let _ = cache.borrow_mut().insert(key, Arc::clone(&image));
    });
    Some(image)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::rotated;

    const GRIZZLY_BEARS_SCAN: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/cards/grizzly_bears__normal.jpg"
    );

    #[test]
    fn test_usage() {
        let image = rotated(Path::new(GRIZZLY_BEARS_SCAN), 12).expect("grizzly bears scan");
        assert_eq!(image.frame_count(), 1);
    }

    #[test]
    fn missing_scan_returns_none() {
        assert!(rotated(Path::new("/nonexistent/card.jpg"), 12).is_none());
    }

    #[test]
    fn negative_degrees_reuse_the_equivalent_positive_frame() {
        let negative = rotated(Path::new(GRIZZLY_BEARS_SCAN), -12).expect("negative angle");
        let positive = rotated(Path::new(GRIZZLY_BEARS_SCAN), 348).expect("positive angle");
        assert_eq!(negative.id, positive.id);
    }
}
