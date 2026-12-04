use image::{Rgba, RgbaImage};

use crate::cards;

pub fn mask_corners(target: &mut RgbaImage, width: f32, height: f32, radius: f32) {
    let (image_width, image_height) = target.dimensions();
    for pixel_y in 0..image_height {
        for pixel_x in 0..image_width {
            let coverage = cards::TiltedImage::rounded_corner_coverage(
                f32::from(u16::try_from(pixel_x).unwrap_or(u16::MAX)) + 0.5,
                f32::from(u16::try_from(pixel_y).unwrap_or(u16::MAX)) + 0.5,
                width,
                height,
                radius,
            );
            if coverage >= 1.0 {
                continue;
            }
            let Some(pixel) = target.get_pixel_mut_checked(pixel_x, pixel_y) else {
                continue;
            };
            let Rgba([red, green, blue, alpha]) = *pixel;
            let masked_alpha = f32::from(alpha) * coverage;
            *pixel = Rgba([
                red,
                green,
                blue,
                u8::try_from(cards::TiltedImage::whole_number(masked_alpha)).unwrap_or(u8::MAX),
            ]);
        }
    }
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::mask_corners;

    #[test]
    fn test_usage() {
        let mut tile = RgbaImage::from_pixel(8, 8, Rgba([1, 2, 3, 255]));
        mask_corners(&mut tile, 8.0, 8.0, 1.5);
        assert_eq!(*tile.get_pixel(4, 4), Rgba([1, 2, 3, 255]));
        assert_eq!(*tile.get_pixel(0, 0), Rgba([1, 2, 3, 0]));
    }
}
