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
    let left_float = source_x.floor();
    let top_float = source_y.floor();
    let right_weight = source_x - left_float;
    let bottom_weight = source_y - top_float;
    let left = cards::TiltedImage::whole_number(left_float);
    let top = cards::TiltedImage::whole_number(top_float);
    let right = cards::TiltedImage::whole_number((left_float + 1.0).min(source_width_f - 1.0));
    let bottom = cards::TiltedImage::whole_number((top_float + 1.0).min(source_height_f - 1.0));
    let Rgba([top_left_red, top_left_green, top_left_blue, top_left_alpha]) =
        *source.get_pixel(left, top);
    let Rgba(
        [
            top_right_red,
            top_right_green,
            top_right_blue,
            top_right_alpha,
        ],
    ) = *source.get_pixel(right, top);
    let Rgba(
        [
            bottom_left_red,
            bottom_left_green,
            bottom_left_blue,
            bottom_left_alpha,
        ],
    ) = *source.get_pixel(left, bottom);
    let Rgba(
        [
            bottom_right_red,
            bottom_right_green,
            bottom_right_blue,
            bottom_right_alpha,
        ],
    ) = *source.get_pixel(right, bottom);
    let top_left_weight = (1.0 - right_weight) * (1.0 - bottom_weight);
    let top_right_weight = right_weight * (1.0 - bottom_weight);
    let bottom_left_weight = (1.0 - right_weight) * bottom_weight;
    let bottom_right_weight = right_weight * bottom_weight;
    let alpha_top = f32::mul_add(
        top_left_weight,
        f32::from(top_left_alpha),
        top_right_weight * f32::from(top_right_alpha),
    );
    let alpha_bottom = f32::mul_add(
        bottom_left_weight,
        f32::from(bottom_left_alpha),
        bottom_right_weight * f32::from(bottom_right_alpha),
    );
    let alpha = alpha_top + alpha_bottom;
    if alpha <= 0.0 {
        return Rgba([0, 0, 0, 0]);
    }
    let red_top = f32::mul_add(
        top_left_weight,
        f32::from(top_left_alpha) * f32::from(top_left_red),
        top_right_weight * f32::from(top_right_alpha) * f32::from(top_right_red),
    );
    let red_bottom = f32::mul_add(
        bottom_left_weight,
        f32::from(bottom_left_alpha) * f32::from(bottom_left_red),
        bottom_right_weight * f32::from(bottom_right_alpha) * f32::from(bottom_right_red),
    );
    let green_top = f32::mul_add(
        top_left_weight,
        f32::from(top_left_alpha) * f32::from(top_left_green),
        top_right_weight * f32::from(top_right_alpha) * f32::from(top_right_green),
    );
    let green_bottom = f32::mul_add(
        bottom_left_weight,
        f32::from(bottom_left_alpha) * f32::from(bottom_left_green),
        bottom_right_weight * f32::from(bottom_right_alpha) * f32::from(bottom_right_green),
    );
    let blue_top = f32::mul_add(
        top_left_weight,
        f32::from(top_left_alpha) * f32::from(top_left_blue),
        top_right_weight * f32::from(top_right_alpha) * f32::from(top_right_blue),
    );
    let blue_bottom = f32::mul_add(
        bottom_left_weight,
        f32::from(bottom_left_alpha) * f32::from(bottom_left_blue),
        bottom_right_weight * f32::from(bottom_right_alpha) * f32::from(bottom_right_blue),
    );
    let channel =
        |value: f32| u8::try_from(cards::TiltedImage::whole_number(value)).unwrap_or(u8::MAX);
    Rgba([
        channel((red_top + red_bottom) / alpha),
        channel((green_top + green_bottom) / alpha),
        channel((blue_top + blue_bottom) / alpha),
        channel(alpha),
    ])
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
