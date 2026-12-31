use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use gpui::RenderImage;
use image::{Frame, imageops};
use mirrorworks::EmbeddedFiles;
use smallvec::smallvec;

const CARD_BACK_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/cards/card_back.jpg");

pub fn back_image(width_px: u32, height_px: u32) -> Option<Arc<RenderImage>> {
    thread_local! {
        static BACK_CACHE: RefCell<HashMap<(u32, u32), Arc<RenderImage>>> =
            RefCell::new(HashMap::new());
    }
    if width_px == 0 || height_px == 0 {
        return None;
    }
    if let Some(cached) =
        BACK_CACHE.with(|cache| cache.borrow().get(&(width_px, height_px)).cloned())
    {
        return Some(cached);
    }
    let bytes = EmbeddedFiles::read(std::path::Path::new(CARD_BACK_PATH))?;
    let source = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let mut picture =
        imageops::resize(&source, width_px, height_px, imageops::FilterType::Lanczos3);
    let (pixels, _) = picture.as_chunks_mut::<4>();
    for pixel in pixels {
        pixel.swap(0, 2);
    }
    let image = Arc::new(RenderImage::new(smallvec![Frame::new(picture)]));
    BACK_CACHE.with(|cache| {
        let _ = cache.borrow_mut().insert((width_px, height_px), Arc::clone(&image));
    });
    Some(image)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::back_image;

    #[test]
    fn test_usage() {
        let first = back_image(64, 90).expect("card back at pile size");
        assert_eq!(first.size(0).width.0, 64);
        assert_eq!(first.size(0).height.0, 90);
        let second = back_image(64, 90).expect("card back again");
        assert!(Arc::ptr_eq(&first, &second), "same size is cached");
        let other = back_image(32, 45).expect("card back at hand size");
        assert!(!Arc::ptr_eq(&first, &other), "each size is shrunk once");
        assert!(back_image(0, 90).is_none());
    }
}
