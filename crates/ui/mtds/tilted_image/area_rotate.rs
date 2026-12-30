use image::{RgbaImage, imageops};

use crate::cards;

pub fn area_rotate(source: &RgbaImage, degrees: f32, width_px: u32, height_px: u32) -> RgbaImage {
    let (source_width, source_height) = source.dimensions();
    let (box_width, box_height) = cards::TiltedImage::rotated_bounds(
        f32::from(u16::try_from(width_px).unwrap_or(u16::MAX)),
        f32::from(u16::try_from(height_px).unwrap_or(u16::MAX)),
        degrees,
    );
    let target_width = cards::TiltedImage::whole_number(box_width);
    let target_height = cards::TiltedImage::whole_number(box_height);
    if source_width == 0 || source_height == 0 || width_px == 0 || height_px == 0 {
        return RgbaImage::new(1, 1);
    }
    let supersample = 2_u32;
    let supersample_f = 2.0_f32;
    let big_width = target_width.saturating_mul(supersample);
    let big_height = target_height.saturating_mul(supersample);
    let radians = degrees.to_radians();
    let (cosine, sine) = (radians.cos(), radians.sin());
    let scale_x = f32::from(u16::try_from(source_width).unwrap_or(u16::MAX))
        / f32::from(u16::try_from(width_px).unwrap_or(u16::MAX));
    let scale_y = f32::from(u16::try_from(source_height).unwrap_or(u16::MAX))
        / f32::from(u16::try_from(height_px).unwrap_or(u16::MAX));
    let source_centre_x = (f32::from(u16::try_from(source_width).unwrap_or(u16::MAX)) - 1.0) * 0.5;
    let source_centre_y = (f32::from(u16::try_from(source_height).unwrap_or(u16::MAX)) - 1.0) * 0.5;
    let target_centre_x = f32::from(u16::try_from(target_width).unwrap_or(u16::MAX)) * 0.5;
    let target_centre_y = f32::from(u16::try_from(target_height).unwrap_or(u16::MAX)) * 0.5;
    let mut big = RgbaImage::new(big_width, big_height);
    for target_y in 0..big_height {
        let offset_y = (f32::from(u16::try_from(target_y).unwrap_or(u16::MAX)) + 0.5)
            / supersample_f
            - target_centre_y;
        for target_x in 0..big_width {
            let offset_x = (f32::from(u16::try_from(target_x).unwrap_or(u16::MAX)) + 0.5)
                / supersample_f
                - target_centre_x;
            let mapped_x =
                (offset_x.mul_add(cosine, offset_y * sine)).mul_add(scale_x, source_centre_x);
            let mapped_y =
                (offset_y.mul_add(cosine, -offset_x * sine)).mul_add(scale_y, source_centre_y);
            if mapped_x < 0.0
                || mapped_y < 0.0
                || mapped_x > f32::from(u16::try_from(source_width).unwrap_or(u16::MAX)) - 1.0
                || mapped_y > f32::from(u16::try_from(source_height).unwrap_or(u16::MAX)) - 1.0
            {
                continue;
            }
            let pixel = cards::TiltedImage::bilinear_pixel(source, mapped_x, mapped_y);
            big.put_pixel(target_x, target_y, pixel);
        }
    }
    imageops::resize(
        &big,
        target_width,
        target_height,
        imageops::FilterType::Lanczos3,
    )
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::area_rotate;

    #[test]
    fn test_usage() {
        let source = RgbaImage::from_pixel(8, 12, Rgba([10, 20, 30, 255]));
        let rotated = area_rotate(&source, 90.0, 8, 12);
        assert_eq!(rotated.dimensions(), (12, 8));
        assert_eq!(*rotated.get_pixel(6, 4), Rgba([10, 20, 30, 255]));
    }

    #[test]
    fn forty_five_degrees_leaves_the_corners_transparent() {
        let source = RgbaImage::from_pixel(16, 24, Rgba([200, 100, 50, 255]));
        let rotated = area_rotate(&source, 45.0, 16, 24);
        let (width, height) = rotated.dimensions();
        let Rgba([_, _, _, top_left_alpha]) = *rotated.get_pixel(0, 0);
        let Rgba([_, _, _, top_right_alpha]) = *rotated.get_pixel(width - 1, 0);
        let Rgba([_, _, _, bottom_left_alpha]) = *rotated.get_pixel(0, height - 1);
        let Rgba([_, _, _, bottom_right_alpha]) = *rotated.get_pixel(width - 1, height - 1);
        assert_eq!(
            [
                top_left_alpha,
                top_right_alpha,
                bottom_left_alpha,
                bottom_right_alpha
            ],
            [0, 0, 0, 0]
        );
        assert_eq!(
            *rotated.get_pixel(width / 2, height / 2),
            Rgba([200, 100, 50, 255])
        );
    }

    #[test]
    fn zero_degrees_keeps_the_size() {
        let mut source = RgbaImage::new(3, 2);
        source.put_pixel(1, 0, Rgba([4, 5, 6, 128]));
        source.put_pixel(2, 1, Rgba([7, 8, 9, 64]));
        let rotated = area_rotate(&source, 0.0, 3, 2);
        assert_eq!(rotated.dimensions(), source.dimensions());
    }
}
