use image::RgbaImage;

use crate::cards;

pub fn bilinear_rotate(source: &RgbaImage, degrees: f32) -> RgbaImage {
    let (source_width, source_height) = source.dimensions();
    let source_width_f = f32::from(u16::try_from(source_width).unwrap_or(u16::MAX));
    let source_height_f = f32::from(u16::try_from(source_height).unwrap_or(u16::MAX));
    let radians = degrees.to_radians();
    let (cosine, sine) = (radians.cos(), radians.sin());
    let (box_width, box_height) =
        cards::TiltedImage::rotated_bounds(source_width_f, source_height_f, degrees);
    let target_width = cards::TiltedImage::whole_number(box_width);
    let target_height = cards::TiltedImage::whole_number(box_height);
    let mut target = RgbaImage::new(target_width, target_height);
    let snap_to_integer = |value: f32| {
        let nearest = value.round();
        if (value - nearest).abs() < 1.0e-4 {
            nearest
        } else {
            value
        }
    };
    let snap_whole_angles = (degrees - degrees.round()).abs() < 1.0e-4;
    for target_y in 0..target_height {
        let offset_y = box_height.mul_add(
            -0.5,
            f32::from(u16::try_from(target_y).unwrap_or(u16::MAX)) + 0.5,
        );
        let mut low = f32::NEG_INFINITY;
        let mut high = f32::INFINITY;
        if cosine.abs() > 1.0e-6 {
            let limit = (source_width_f - 1.0) * 0.5;
            let first = f32::mul_add(offset_y, -sine, -limit) / cosine;
            let last = f32::mul_add(offset_y, -sine, limit) / cosine;
            low = low.max(first.min(last));
            high = high.min(first.max(last));
        }
        if sine.abs() > 1.0e-6 {
            let limit = (source_height_f - 1.0) * 0.5;
            let first = f32::mul_add(offset_y, cosine, -limit) / sine;
            let last = f32::mul_add(offset_y, cosine, limit) / sine;
            low = low.max(first.min(last));
            high = high.min(first.max(last));
        }
        let centre = box_width.mul_add(0.5, -0.5);
        let start = cards::TiltedImage::whole_number(low + centre - 2.0);
        let end = cards::TiltedImage::whole_number(high + centre + 2.0).min(target_width);
        if low > high || start >= end {
            continue;
        }
        for target_x in start..end {
            let offset_x = box_width.mul_add(
                -0.5,
                f32::from(u16::try_from(target_x).unwrap_or(u16::MAX)) + 0.5,
            );
            let mapped_x =
                (source_width_f - 1.0).mul_add(0.5, offset_x.mul_add(cosine, offset_y * sine));
            let mapped_y =
                (source_height_f - 1.0).mul_add(0.5, offset_y.mul_add(cosine, -offset_x * sine));
            let source_x = if snap_whole_angles {
                snap_to_integer(mapped_x)
            } else {
                mapped_x
            };
            let source_y = if snap_whole_angles {
                snap_to_integer(mapped_y)
            } else {
                mapped_y
            };
            if source_x < 0.0
                || source_y < 0.0
                || source_x > source_width_f - 1.0
                || source_y > source_height_f - 1.0
            {
                continue;
            }
            let pixel = cards::TiltedImage::bilinear_pixel(source, source_x, source_y);
            target.put_pixel(target_x, target_y, pixel);
        }
    }
    target
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::bilinear_rotate;

    #[test]
    fn test_usage() {
        let source = RgbaImage::from_pixel(4, 6, Rgba([10, 20, 30, 255]));
        let rotated = bilinear_rotate(&source, 90.0);
        assert_eq!(rotated.dimensions(), (6, 4));
        assert_eq!(*rotated.get_pixel(0, 0), Rgba([10, 20, 30, 255]));
    }

    #[test]
    fn zero_degrees_preserves_every_pixel() {
        let mut source = RgbaImage::new(3, 2);
        source.put_pixel(0, 0, Rgba([1, 2, 3, 255]));
        source.put_pixel(1, 0, Rgba([4, 5, 6, 128]));
        source.put_pixel(2, 1, Rgba([7, 8, 9, 64]));
        let rotated = bilinear_rotate(&source, 0.0);
        assert_eq!(rotated.dimensions(), source.dimensions());
        for (x, y, _) in source.enumerate_pixels() {
            assert_eq!(*rotated.get_pixel(x, y), *source.get_pixel(x, y));
        }
    }

    #[test]
    fn forty_five_degrees_leaves_the_corners_transparent() {
        let source = RgbaImage::from_pixel(8, 12, Rgba([200, 100, 50, 255]));
        let rotated = bilinear_rotate(&source, 45.0);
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
        let wide_source = RgbaImage::from_pixel(110, 100, Rgba([200, 100, 50, 255]));
        let wide_rotated = bilinear_rotate(&wide_source, 40.0);
        let wide_opaque_pixels = wide_rotated
            .pixels()
            .filter(|pixel| {
                let Rgba([_, _, _, alpha]) = **pixel;
                alpha > 0
            })
            .count();
        assert!(
            wide_opaque_pixels >= (110 - 1) * (100 - 1),
            "40-degree rotation lost pixels: {wide_opaque_pixels} opaque, expected at least 10791"
        );
    }
}
