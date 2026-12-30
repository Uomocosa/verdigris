use std::sync::Arc;

use atomic_delegate_macros::atomic_delegates;
use image::RgbaImage;

use crate::cards;

#[derive(Clone, Debug)]
pub enum TiltSource {
    Picture { key: u64, image: Arc<RgbaImage> },
}

impl TiltSource {
    #[must_use]
    pub const fn key(&self) -> cards::TiltSourceKey {
        match self {
            Self::Picture { key, .. } => cards::TiltSourceKey::Picture(*key),
        }
    }
}

#[atomic_delegates]
impl TiltSource {
    #[must_use]
    pub fn display_source(&self, width_px: u32, height_px: u32) -> Option<Arc<RgbaImage>> {}
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use image::RgbaImage;

    use super::TiltSource;

    #[test]
    fn test_usage() {
        let picture = TiltSource::Picture {
            key: 7,
            image: Arc::new(RgbaImage::from_pixel(4, 5, image::Rgba([1, 2, 3, 255]))),
        };
        assert!(matches!(
            picture.key(),
            crate::cards::TiltSourceKey::Picture(7)
        ));
        assert_eq!(
            picture.display_source(4, 5).expect("picture").dimensions(),
            (4, 5)
        );
    }
}
