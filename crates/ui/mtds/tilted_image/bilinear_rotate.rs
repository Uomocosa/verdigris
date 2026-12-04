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
    for target_y in 0..target_height {
        let offset_y = box_height.mul_add(
            -0.5,
            f32::from(u16::try_from(target_y).unwrap_or(u16::MAX)) + 0.5,
        );
        for target_x in 0..target_width {
            let offset_x = box_width.mul_add(
                -0.5,
                f32::from(u16::try_from(target_x).unwrap_or(u16::MAX)) + 0.5,
            );
            let source_x = snap_to_integer(
                (source_width_f - 1.0).mul_add(0.5, offset_x.mul_add(cosine, offset_y * sine)),
            );
            let source_y = snap_to_integer(
                (source_height_f - 1.0).mul_add(0.5, offset_y.mul_add(cosine, -offset_x * sine)),
            );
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
    }
}
