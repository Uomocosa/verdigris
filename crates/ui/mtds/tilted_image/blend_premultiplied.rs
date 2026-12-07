use image::Rgba;

use crate::cards;

pub fn blend_premultiplied(
    right_weight: f32,
    bottom_weight: f32,
    top_left: Rgba<u8>,
    top_right: Rgba<u8>,
    bottom_left: Rgba<u8>,
    bottom_right: Rgba<u8>,
) -> Rgba<u8> {
    let Rgba([top_left_red, top_left_green, top_left_blue, top_left_alpha]) = top_left;
    let Rgba(
        [
            top_right_red,
            top_right_green,
            top_right_blue,
            top_right_alpha,
        ],
    ) = top_right;
    let Rgba(
        [
            bottom_left_red,
            bottom_left_green,
            bottom_left_blue,
            bottom_left_alpha,
        ],
    ) = bottom_left;
    let Rgba(
        [
            bottom_right_red,
            bottom_right_green,
            bottom_right_blue,
            bottom_right_alpha,
        ],
    ) = bottom_right;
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
    use image::Rgba;

    use crate::cards;

    #[test]
    fn test_usage() {
        let blended = cards::TiltedImage::blend_premultiplied(
            0.0,
            0.0,
            Rgba([40, 80, 120, 255]),
            Rgba([0, 0, 0, 0]),
            Rgba([0, 0, 0, 0]),
            Rgba([0, 0, 0, 0]),
        );
        assert_eq!(blended, Rgba([40, 80, 120, 255]));
    }

    #[test]
    fn fully_transparent_neighbours_stay_transparent() {
        let transparent = Rgba([0, 0, 0, 0]);
        let blended = cards::TiltedImage::blend_premultiplied(
            0.5,
            0.5,
            transparent,
            transparent,
            transparent,
            transparent,
        );
        assert_eq!(blended, transparent);
    }
}
