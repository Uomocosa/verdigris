use std::path::{Path, PathBuf};
use std::sync::Arc;

use atomic_delegate_macros::atomic_delegates;
use gpui::{App, IntoElement, RenderImage, RenderOnce, Window};
use image::RgbaImage;

use crate::cards;

pub type RotatedFrameKey = (cards::TiltSourceKey, i32, u32, u32);

#[derive(IntoElement)]
pub struct TiltedImage {
    pub path: PathBuf,
    pub degrees: f32,
    pub width: f32,
    pub height: f32,
}

#[atomic_delegates]
impl RenderOnce for TiltedImage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[atomic_delegates]
impl TiltedImage {
    #[must_use]
    pub fn rotated(
        source: &cards::TiltSource,
        degrees: i32,
        width_px: u32,
        height_px: u32,
    ) -> Option<Arc<RenderImage>> {
    }
}

#[atomic_delegates]
impl TiltedImage {
    pub(crate) fn decoded_source(path: &Path) -> Option<Arc<RgbaImage>> {}

    pub(crate) fn display_source(
        path: &Path,
        width_px: u32,
        height_px: u32,
    ) -> Option<Arc<RgbaImage>> {
    }

    pub(crate) fn rounded_corner_coverage(
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        radius: f32,
    ) -> f32 {
    }

    pub(crate) fn whole_number(value: f32) -> u32 {}

    pub(crate) fn fixed_point_index(value: f32) -> u32 {}

    pub(crate) fn blend_opaque(
        horizontal: u32,
        vertical: u32,
        top_left: image::Rgba<u8>,
        top_right: image::Rgba<u8>,
        bottom_left: image::Rgba<u8>,
        bottom_right: image::Rgba<u8>,
    ) -> image::Rgba<u8> {
    }

    pub(crate) fn blend_premultiplied(
        right_weight: f32,
        bottom_weight: f32,
        top_left: image::Rgba<u8>,
        top_right: image::Rgba<u8>,
        bottom_left: image::Rgba<u8>,
        bottom_right: image::Rgba<u8>,
    ) -> image::Rgba<u8> {
    }

    pub(crate) fn bilinear_rotate(source: &RgbaImage, degrees: f32) -> RgbaImage {}

    pub(crate) fn bilinear_pixel(
        source: &RgbaImage,
        source_x: f32,
        source_y: f32,
    ) -> image::Rgba<u8> {
    }

    pub(crate) fn rotated_bounds(width: f32, height: f32, degrees: f32) -> (f32, f32) {}
}

#[rustfmt::skip]
impl TiltedImage {
    pub(crate) fn whole_degrees(degrees: f32) -> i32 { degrees.round().to_string().parse().unwrap_or(0) }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::time::Instant;

    use gpui::{App, IntoElement as _};
    use lele_preview_core::scene::Kind;

    use crate::cards;
    use crate::testing::{self, PreviewElement};
    use crate::views::{CARD_ASPECT, HAND_CARD_HEIGHT};

    use super::TiltedImage;

    const GRIZZLY_BEARS_SCAN: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/cards/grizzly_bears__normal.jpg"
    );

    #[test]
    fn tilted_image_ui_png_preview() {
        let config = testing::preview_config(1280, 520);
        let height = HAND_CARD_HEIGHT;
        let width = HAND_CARD_HEIGHT * CARD_ASPECT;
        let cases = [
            (0.0_f32, "0_degrees"),
            (-12.0_f32, "minus_12_degrees"),
            (12.0_f32, "plus_12_degrees"),
            (45.0_f32, "45_degrees"),
            (90.0_f32, "90_degrees"),
        ];
        let elements: Vec<PreviewElement> = cases
            .into_iter()
            .map(|(degrees, label)| PreviewElement {
                label: label.to_owned(),
                build: Box::new(move |_cx: &mut App| {
                    TiltedImage {
                        path: PathBuf::from(GRIZZLY_BEARS_SCAN),
                        degrees,
                        width,
                        height,
                    }
                    .into_any_element()
                }),
            })
            .collect();
        let scene = testing::preview_scene("tilted_image", Kind::Component, elements);
        scene.run(&config).expect("tilted image PNG previews");
    }

    #[test]
    fn rotating_grizzly_bears_scan_by_45_degrees() {
        let path = Path::new(GRIZZLY_BEARS_SCAN);
        let (width_px, height_px) = (292_u32, 408_u32);

        let started = Instant::now();
        let _decoded = TiltedImage::decoded_source(path).expect("scan decodes");
        let decode = started.elapsed();

        let started = Instant::now();
        let _display = TiltedImage::display_source(path, width_px, height_px)
            .expect("scan scales to the display size");
        let resize = started.elapsed();

        let display = TiltedImage::display_source(path, width_px, height_px)
            .expect("display source is cached");
        let started = Instant::now();
        let rotated_pixels = TiltedImage::bilinear_rotate(&display, 45.0);
        let bilinear = started.elapsed();

        let started = Instant::now();
        let image = TiltedImage::rotated(
            &cards::TiltSource::Scan(path.to_path_buf()),
            45,
            width_px,
            height_px,
        )
        .expect("grizzly bears scan rotates");
        let rotate = started.elapsed();

        assert_eq!(image.frame_count(), 1);
        eprintln!(
            "45-degree rotate of grizzly_bears__normal.jpg at {width_px}x{height_px}: decode+mask {decode:?}, resize {resize:?}, bilinear {bilinear:?}, rotate {rotate:?} (bilinear pixels {}x{})",
            rotated_pixels.width(),
            rotated_pixels.height()
        );
    }

    #[test]
    fn test_usage() {
        let view = TiltedImage {
            path: PathBuf::from(GRIZZLY_BEARS_SCAN),
            degrees: 12.0,
            width: HAND_CARD_HEIGHT * CARD_ASPECT,
            height: HAND_CARD_HEIGHT,
        };
        assert_eq!(view.degrees, 12.0);
        assert!(view.path.exists());
    }
}
