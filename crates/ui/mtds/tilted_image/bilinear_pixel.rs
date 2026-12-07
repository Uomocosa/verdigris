use image::{Rgba, RgbaImage};

use crate::cards;

pub fn bilinear_pixel(source: &RgbaImage, source_x: f32, source_y: f32) -> Rgba<u8> {
    let (source_width, source_height) = source.dimensions();
    let source_width_f = f32::from(u16::try_from(source_width).unwrap_or(u16::MAX));
    let source_height_f = f32::from(u16::try_from(source_height).unwrap_or(u16::MAX));
    if source_x < 0.0
        || source_y < 0.0
        || source_x > source_width_f - 1.0
        || source_y > source_height_f - 1.0
    {
        return Rgba([0, 0, 0, 0]);
    }
    let horizontal_fixed = cards::TiltedImage::fixed_point_index(source_x * 256.0);
    let vertical_fixed = cards::TiltedImage::fixed_point_index(source_y * 256.0);
    let horizontal = horizontal_fixed & 0xFF;
    let vertical = vertical_fixed & 0xFF;
    let left = horizontal_fixed >> 8;
    let top = vertical_fixed >> 8;
    let right = left.saturating_add(1).min(source_width.saturating_sub(1));
    let bottom = top.saturating_add(1).min(source_height.saturating_sub(1));
    let top_left = *source.get_pixel(left, top);
    let top_right = *source.get_pixel(right, top);
    let bottom_left = *source.get_pixel(left, bottom);
    let bottom_right = *source.get_pixel(right, bottom);
    let Rgba([_, _, _, top_left_alpha]) = top_left;
    let Rgba([_, _, _, top_right_alpha]) = top_right;
    let Rgba([_, _, _, bottom_left_alpha]) = bottom_left;
    let Rgba([_, _, _, bottom_right_alpha]) = bottom_right;
    if top_left_alpha == u8::MAX
        && top_right_alpha == u8::MAX
        && bottom_left_alpha == u8::MAX
        && bottom_right_alpha == u8::MAX
    {
        return cards::TiltedImage::blend_opaque(
            horizontal,
            vertical,
            top_left,
            top_right,
            bottom_left,
            bottom_right,
        );
    }
    let right_weight = f32::from(u16::try_from(horizontal).unwrap_or(u16::MAX)) / 256.0;
    let bottom_weight = f32::from(u16::try_from(vertical).unwrap_or(u16::MAX)) / 256.0;
    cards::TiltedImage::blend_premultiplied(
        right_weight,
        bottom_weight,
        top_left,
        top_right,
        bottom_left,
        bottom_right,
    )
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use crate::cards;

    #[test]
    fn test_usage() {
        let source = RgbaImage::from_pixel(4, 4, Rgba([40, 80, 120, 255]));
        assert_eq!(
            cards::TiltedImage::bilinear_pixel(&source, 1.0, 2.0),
            Rgba([40, 80, 120, 255])
        );
    }

    #[test]
    fn outside_the_source_is_transparent() {
        let source = RgbaImage::from_pixel(4, 4, Rgba([40, 80, 120, 255]));
        assert_eq!(
            cards::TiltedImage::bilinear_pixel(&source, -0.5, 2.0),
            Rgba([0, 0, 0, 0])
        );
        assert_eq!(
            cards::TiltedImage::bilinear_pixel(&source, 4.0, 2.0),
            Rgba([0, 0, 0, 0])
        );
    }
}
