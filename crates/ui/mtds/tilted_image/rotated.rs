use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use gpui::RenderImage;
use image::{Frame, imageops};
use smallvec::smallvec;

use crate::cards;

pub fn rotated(
    source: &cards::TiltSource,
    degrees: i32,
    width_px: u32,
    height_px: u32,
) -> Option<Arc<RenderImage>> {
    thread_local! {
        static ROTATED_CACHE: RefCell<HashMap<cards::RotatedFrameKey, Arc<RenderImage>>> =
            RefCell::new(HashMap::new());
    }
    let degrees = degrees.rem_euclid(360);
    let key = (source.key(), degrees, width_px, height_px);
    if let Some(cached) = ROTATED_CACHE.with(|cache| cache.borrow().get(&key).cloned()) {
        return Some(cached);
    }
    let image_source = source.display_source(width_px, height_px)?;
    let whole_degrees = i16::try_from(degrees).unwrap_or(0);
    let rotated = match degrees {
        0 => image_source.as_ref().clone(),
        90 => imageops::rotate90(image_source.as_ref()),
        180 => imageops::rotate180(image_source.as_ref()),
        270 => imageops::rotate270(image_source.as_ref()),
        _ => cards::TiltedImage::bilinear_rotate(image_source.as_ref(), f32::from(whole_degrees)),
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
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    use image::{Rgba, RgbaImage};

    use crate::cards;

    use super::rotated;

    const GRIZZLY_BEARS_SCAN: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/cards/grizzly_bears__normal.jpg"
    );

    #[test]
    fn test_usage() {
        let source = cards::TiltSource::Scan(Path::new(GRIZZLY_BEARS_SCAN).to_path_buf());
        let image = rotated(&source, 12, 146, 204).expect("grizzly bears scan");
        assert_eq!(image.frame_count(), 1);
    }

    #[test]
    fn missing_scan_returns_none() {
        let missing = cards::TiltSource::Scan(PathBuf::from("/nonexistent/card.jpg"));
        assert!(rotated(&missing, 12, 146, 204).is_none());
    }

    #[test]
    fn negative_degrees_reuse_the_equivalent_positive_frame() {
        let source = cards::TiltSource::Scan(Path::new(GRIZZLY_BEARS_SCAN).to_path_buf());
        let negative = rotated(&source, -12, 146, 204).expect("negative angle");
        let positive = rotated(&source, 348, 146, 204).expect("positive angle");
        assert_eq!(negative.id, positive.id);
    }

    #[test]
    fn each_display_size_gets_its_own_frame() {
        let source = cards::TiltSource::Scan(Path::new(GRIZZLY_BEARS_SCAN).to_path_buf());
        let small = rotated(&source, 45, 146, 204).expect("small frame");
        let large = rotated(&source, 45, 292, 408).expect("large frame");
        assert_ne!(small.id, large.id);
    }

    #[test]
    fn a_picture_source_rotates_from_memory() {
        let picture = cards::TiltSource::Picture {
            key: 12345,
            image: Arc::new(RgbaImage::from_pixel(20, 18, Rgba([10, 20, 30, 255]))),
        };
        let image = rotated(&picture, 90, 20, 18).expect("picture frame");
        assert_eq!(image.frame_count(), 1);
        let same = rotated(&picture, 90, 20, 18).expect("cached picture frame");
        assert_eq!(image.id, same.id);
    }
}
