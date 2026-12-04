use atomic_delegate_macros::atomic_delegates;
use image::{Rgba, RgbaImage};

pub struct TileShape;

#[atomic_delegates]
impl TileShape {
    #[must_use]
    pub fn rgb(value: u32) -> Rgba<u8> {}

    pub fn blend(target: &mut RgbaImage, x: i32, y: i32, color: Rgba<u8>, coverage: f32) {}

    pub fn rounded_fill(
        target: &mut RgbaImage,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        radius: f32,
        color: Rgba<u8>,
    ) {
    }

    pub fn rounded_gradient(
        target: &mut RgbaImage,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        radius: f32,
        top: Rgba<u8>,
        bottom: Rgba<u8>,
    ) {
    }

    pub fn rounded_ring(
        target: &mut RgbaImage,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        radius: f32,
        border_width: f32,
        color: Rgba<u8>,
    ) {
    }

    pub fn cover_art(target: &mut RgbaImage, art: &RgbaImage, x: i32, y: i32, radius: f32) {}

    pub fn mask_corners(target: &mut RgbaImage, width: f32, height: f32, radius: f32) {}
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::TileShape;

    #[test]
    fn test_usage() {
        let mut tile = RgbaImage::from_pixel(8, 8, Rgba([0, 0, 0, 0]));
        TileShape::rounded_fill(&mut tile, 0.0, 0.0, 8.0, 8.0, 2.0, Rgba([10, 20, 30, 255]));
        assert_eq!(*tile.get_pixel(4, 4), Rgba([10, 20, 30, 255]));
        TileShape::rounded_ring(
            &mut tile,
            0.0,
            0.0,
            8.0,
            8.0,
            2.0,
            1.0,
            Rgba([40, 0, 0, 255]),
        );
        TileShape::rounded_gradient(
            &mut tile,
            0.0,
            0.0,
            8.0,
            8.0,
            2.0,
            Rgba([1, 2, 3, 255]),
            Rgba([4, 5, 6, 255]),
        );
        let art = RgbaImage::from_pixel(8, 8, Rgba([200, 100, 50, 255]));
        TileShape::cover_art(&mut tile, &art, 0, 0, 2.0);
        TileShape::mask_corners(&mut tile, 8.0, 8.0, 2.0);
        TileShape::blend(&mut tile, 4, 4, Rgba([9, 9, 9, 255]), 1.0);
        assert_eq!(*tile.get_pixel(0, 0), Rgba([0, 0, 0, 0]));
    }
}
