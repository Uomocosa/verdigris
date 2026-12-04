use atomic_delegate_macros::atomic_delegates;
use image::{Rgba, RgbaImage};

pub struct TileText;

#[atomic_delegates]
impl TileText {
    pub fn draw_line(
        target: &mut RgbaImage,
        text: &str,
        font_bytes: &'static [u8],
        size_px: f32,
        weight: f32,
        color: Rgba<u8>,
        left: f32,
        centre_y: f32,
        max_width: f32,
    ) -> Option<f32> {
    }
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::TileText;

    const INTER: &[u8] = include_bytes!("../../assets/fonts/Inter.ttf");

    #[test]
    fn test_usage() {
        let mut tile = RgbaImage::from_pixel(60, 24, Rgba([0, 0, 0, 0]));
        let width = TileText::draw_line(
            &mut tile,
            "2/2",
            INTER,
            13.0,
            700.0,
            Rgba([0, 0, 0, 255]),
            2.0,
            12.0,
            56.0,
        )
        .expect("Inter renders P/T");
        assert!(width > 0.0);
        assert!(tile.pixels().any(|pixel| pixel.0[3] > 0));
    }
}
