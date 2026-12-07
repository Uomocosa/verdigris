use image::Rgba;

pub fn blend_opaque(
    horizontal: u32,
    vertical: u32,
    top_left: Rgba<u8>,
    top_right: Rgba<u8>,
    bottom_left: Rgba<u8>,
    bottom_right: Rgba<u8>,
) -> Rgba<u8> {
    let left_weight = 256_u32.saturating_sub(horizontal);
    let top_weight = 256_u32.saturating_sub(vertical);
    let blend = |top_left: u8, top_right: u8, bottom_left: u8, bottom_right: u8| {
        let top = u32::from(top_left)
            .saturating_mul(left_weight)
            .saturating_add(u32::from(top_right).saturating_mul(horizontal));
        let bottom = u32::from(bottom_left)
            .saturating_mul(left_weight)
            .saturating_add(u32::from(bottom_right).saturating_mul(horizontal));
        top.saturating_mul(top_weight).saturating_add(bottom.saturating_mul(vertical)) >> 16
    };
    let Rgba([top_left_red, top_left_green, top_left_blue, _]) = top_left;
    let Rgba([top_right_red, top_right_green, top_right_blue, _]) = top_right;
    let Rgba([bottom_left_red, bottom_left_green, bottom_left_blue, _]) = bottom_left;
    let Rgba([bottom_right_red, bottom_right_green, bottom_right_blue, _]) = bottom_right;
    Rgba([
        u8::try_from(blend(
            top_left_red,
            top_right_red,
            bottom_left_red,
            bottom_right_red,
        ))
        .unwrap_or(u8::MAX),
        u8::try_from(blend(
            top_left_green,
            top_right_green,
            bottom_left_green,
            bottom_right_green,
        ))
        .unwrap_or(u8::MAX),
        u8::try_from(blend(
            top_left_blue,
            top_right_blue,
            bottom_left_blue,
            bottom_right_blue,
        ))
        .unwrap_or(u8::MAX),
        u8::MAX,
    ])
}

#[cfg(test)]
mod tests {
    use image::Rgba;

    use crate::cards;

    #[test]
    fn test_usage() {
        let blended = cards::TiltedImage::blend_opaque(
            0,
            0,
            Rgba([10, 20, 30, 255]),
            Rgba([40, 50, 60, 255]),
            Rgba([70, 80, 90, 255]),
            Rgba([100, 110, 120, 255]),
        );
        assert_eq!(blended, Rgba([10, 20, 30, 255]));
    }

    #[test]
    fn halfway_blend_averages_neighbours() {
        let blended = cards::TiltedImage::blend_opaque(
            128,
            128,
            Rgba([0, 0, 0, 255]),
            Rgba([200, 200, 200, 255]),
            Rgba([200, 200, 200, 255]),
            Rgba([0, 0, 0, 255]),
        );
        assert_eq!(blended[0], 100);
        assert_eq!(blended[3], 255);
    }
}
