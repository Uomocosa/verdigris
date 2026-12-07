use std::path::PathBuf;
use std::sync::Arc;

use atomic_delegate_macros::atomic_delegates;
use image::RgbaImage;

use crate::cards;

#[derive(Clone, Debug)]
pub enum TiltSource {
    Scan(PathBuf),
    Picture { key: u64, image: Arc<RgbaImage> },
}

impl TiltSource {
    #[must_use]
    pub fn key(&self) -> cards::TiltSourceKey {
        match self {
            Self::Scan(path) => cards::TiltSourceKey::Scan(path.clone()),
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
    use std::path::Path;
    use std::sync::Arc;

    use image::RgbaImage;

    use super::TiltSource;

    const GRIZZLY_BEARS_SCAN: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/cards/grizzly_bears__normal.jpg"
    );

    #[test]
    fn test_usage() {
        let scan = TiltSource::Scan(Path::new(GRIZZLY_BEARS_SCAN).to_path_buf());
        assert!(scan.display_source(146, 204).is_some());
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
