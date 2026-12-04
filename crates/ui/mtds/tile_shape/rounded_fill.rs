use image::{Rgba, RgbaImage};

use crate::cards;

pub fn rounded_fill(
    target: &mut RgbaImage,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    radius: f32,
    color: Rgba<u8>,
) {
    let first_x = i32::try_from(cards::TiltedImage::whole_number(x.floor())).unwrap_or(i32::MAX);
    let last_x =
        i32::try_from(cards::TiltedImage::whole_number((x + width).ceil())).unwrap_or(i32::MIN);
    let first_y = i32::try_from(cards::TiltedImage::whole_number(y.floor())).unwrap_or(i32::MAX);
    let last_y =
        i32::try_from(cards::TiltedImage::whole_number((y + height).ceil())).unwrap_or(i32::MIN);
    for pixel_y in first_y..last_y {
        let centre_y = f32::from(i16::try_from(pixel_y).unwrap_or(i16::MAX)) + 0.5 - y;
        for pixel_x in first_x..last_x {
            let centre_x = f32::from(i16::try_from(pixel_x).unwrap_or(i16::MAX)) + 0.5 - x;
            let coverage = cards::TiltedImage::rounded_corner_coverage(
                centre_x, centre_y, width, height, radius,
            );
            cards::TileShape::blend(target, pixel_x, pixel_y, color, coverage);
        }
    }
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use crate::cards;

    use super::rounded_fill;

    #[test]
    fn test_usage() {
        let mut tile = RgbaImage::from_pixel(6, 6, Rgba([0, 0, 0, 0]));
        rounded_fill(&mut tile, 0.0, 0.0, 6.0, 6.0, 1.5, Rgba([20, 30, 40, 255]));
        assert_eq!(*tile.get_pixel(3, 3), Rgba([20, 30, 40, 255]));
        assert_eq!(*tile.get_pixel(0, 0), Rgba([0, 0, 0, 0]));
        let coverage = cards::TiltedImage::rounded_corner_coverage(3.5, 3.5, 6.0, 6.0, 1.5);
        assert_eq!(coverage, 1.0);
    }
}
