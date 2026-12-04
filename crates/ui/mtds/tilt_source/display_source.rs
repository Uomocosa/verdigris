use std::sync::Arc;

use image::{RgbaImage, imageops};

use crate::cards;

pub fn display_source(
    source: &cards::TiltSource,
    width_px: u32,
    height_px: u32,
) -> Option<Arc<RgbaImage>> {
    match source {
        cards::TiltSource::Scan(path) => {
            cards::TiltedImage::display_source(path, width_px, height_px)
        }
        cards::TiltSource::Picture { image, .. } => {
            if image.dimensions() == (width_px, height_px) {
                return Some(Arc::clone(image));
            }
            if width_px == 0 || height_px == 0 {
                return None;
            }
            Some(Arc::new(imageops::resize(
                image.as_ref(),
                width_px,
                height_px,
                imageops::FilterType::Triangle,
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use image::{Rgba, RgbaImage};

    use crate::cards;

    use super::display_source;

    #[test]
    fn test_usage() {
        let picture = cards::TiltSource::Picture {
            key: 1,
            image: Arc::new(RgbaImage::from_pixel(4, 6, Rgba([8, 9, 10, 255]))),
        };
        let same = display_source(&picture, 4, 6).expect("same size");
        let scaled = display_source(&picture, 2, 3).expect("scaled size");
        assert_eq!(same.dimensions(), (4, 6));
        assert_eq!(scaled.dimensions(), (2, 3));
        let cards::TiltSource::Picture { image, .. } = picture else {
            panic!("picture source");
        };
        assert!(Arc::ptr_eq(&image, &same));
    }
}
