use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use image::{Rgba, RgbaImage};

use crate::cards;

pub fn decoded_source(path: &Path) -> Option<Arc<RgbaImage>> {
    thread_local! {
        static DECODED_CACHE: RefCell<HashMap<PathBuf, Arc<RgbaImage>>> =
            RefCell::new(HashMap::new());
    }
    if let Some(cached) = DECODED_CACHE.with(|cache| cache.borrow().get(path).cloned()) {
        return Some(cached);
    }
    let mut source = image::open(path).ok()?.into_rgba8();
    let (width, height) = source.dimensions();
    let width_f = f32::from(u16::try_from(width).unwrap_or(u16::MAX));
    let height_f = f32::from(u16::try_from(height).unwrap_or(u16::MAX));
    let radius = width_f * 0.045;
    for (x, y, pixel) in source.enumerate_pixels_mut() {
        let coverage = cards::TiltedImage::rounded_corner_coverage(
            f32::from(u16::try_from(x).unwrap_or(u16::MAX)) + 0.5,
            f32::from(u16::try_from(y).unwrap_or(u16::MAX)) + 0.5,
            width_f,
            height_f,
            radius,
        );
        if coverage >= 1.0 {
            continue;
        }
        let Rgba([red, green, blue, alpha]) = *pixel;
        let masked_alpha = f32::from(alpha) * coverage;
        *pixel = Rgba([
            red,
            green,
            blue,
            u8::try_from(cards::TiltedImage::whole_number(masked_alpha)).unwrap_or(u8::MAX),
        ]);
    }
    let source = Arc::new(source);
    DECODED_CACHE.with(|cache| {
        let _ = cache.borrow_mut().insert(path.to_path_buf(), Arc::clone(&source));
    });
    Some(source)
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use image::Rgba;

    use super::decoded_source;

    const GRIZZLY_BEARS_SCAN: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/cards/grizzly_bears__normal.jpg"
    );

    #[test]
    fn test_usage() {
        let source = decoded_source(Path::new(GRIZZLY_BEARS_SCAN)).expect("grizzly bears scan");
        let (width, height) = source.dimensions();
        assert!(width > 0 && height > 0);
    }

    #[test]
    fn mask_makes_the_outer_corners_transparent_and_reuses_the_decode() {
        let first = decoded_source(Path::new(GRIZZLY_BEARS_SCAN)).expect("first decode");
        let (width, height) = first.dimensions();
        let Rgba([_, _, _, top_left]) = *first.get_pixel(0, 0);
        let Rgba([_, _, _, bottom_right]) = *first.get_pixel(width - 1, height - 1);
        assert_eq!((top_left, bottom_right), (0, 0));
        let second = decoded_source(Path::new(GRIZZLY_BEARS_SCAN)).expect("cached decode");
        assert!(Arc::ptr_eq(&first, &second));
    }

    #[test]
    fn missing_scan_returns_none() {
        assert!(decoded_source(Path::new("/nonexistent/card.jpg")).is_none());
    }
}
