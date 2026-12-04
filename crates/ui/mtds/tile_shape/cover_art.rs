use image::RgbaImage;

use crate::cards;

pub fn cover_art(target: &mut RgbaImage, art: &RgbaImage, x: i32, y: i32, radius: f32) {
    let (art_width, art_height) = art.dimensions();
    for pixel_y in 0..art_height {
        for pixel_x in 0..art_width {
            let target_x = i32::try_from(pixel_x).unwrap_or(i32::MAX).saturating_add(x);
            let target_y = i32::try_from(pixel_y).unwrap_or(i32::MAX).saturating_add(y);
            let local_x = f32::from(u16::try_from(pixel_x).unwrap_or(u16::MAX)) + 0.5;
            let local_y = f32::from(u16::try_from(pixel_y).unwrap_or(u16::MAX)) + 0.5;
            let coverage = cards::TiltedImage::rounded_corner_coverage(
                local_x,
                local_y,
                f32::from(u16::try_from(art_width).unwrap_or(u16::MAX)),
                f32::from(u16::try_from(art_height).unwrap_or(u16::MAX)),
                radius,
            );
            if let Some(color) = art.get_pixel_checked(pixel_x, pixel_y) {
                cards::TileShape::blend(target, target_x, target_y, *color, coverage);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::cover_art;

    #[test]
    fn test_usage() {
        let mut tile = RgbaImage::from_pixel(4, 4, Rgba([0, 0, 0, 255]));
        let art = RgbaImage::from_pixel(4, 4, Rgba([10, 20, 30, 255]));
        cover_art(&mut tile, &art, 0, 0, 1.0);
        assert_eq!(*tile.get_pixel(2, 2), Rgba([10, 20, 30, 255]));
        assert_eq!(*tile.get_pixel(0, 0), Rgba([0, 0, 0, 255]));
    }
}
