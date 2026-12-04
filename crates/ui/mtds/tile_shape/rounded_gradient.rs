use image::{Rgba, RgbaImage};

use crate::cards;

pub fn rounded_gradient(
    target: &mut RgbaImage,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    radius: f32,
    top: Rgba<u8>,
    bottom: Rgba<u8>,
) {
    let first_x = i32::try_from(cards::TiltedImage::whole_number(x.floor())).unwrap_or(i32::MAX);
    let last_x =
        i32::try_from(cards::TiltedImage::whole_number((x + width).ceil())).unwrap_or(i32::MIN);
    let first_y = i32::try_from(cards::TiltedImage::whole_number(y.floor())).unwrap_or(i32::MAX);
    let last_y =
        i32::try_from(cards::TiltedImage::whole_number((y + height).ceil())).unwrap_or(i32::MIN);
    let Rgba([top_red, top_green, top_blue, top_alpha]) = top;
    let Rgba([bottom_red, bottom_green, bottom_blue, bottom_alpha]) = bottom;
    let mix_channel = |from: u8, to: u8, fraction: f32| {
        u8::try_from(cards::TiltedImage::whole_number(
            f32::from(from).mul_add(1.0 - fraction, f32::from(to) * fraction),
        ))
        .unwrap_or(u8::MAX)
    };
    for pixel_y in first_y..last_y {
        let centre_y = f32::from(i16::try_from(pixel_y).unwrap_or(i16::MAX)) + 0.5 - y;
        let fraction = (centre_y / height).clamp(0.0, 1.0);
        let color = Rgba([
            mix_channel(top_red, bottom_red, fraction),
            mix_channel(top_green, bottom_green, fraction),
            mix_channel(top_blue, bottom_blue, fraction),
            mix_channel(top_alpha, bottom_alpha, fraction),
        ]);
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

    use super::rounded_gradient;

    #[test]
    fn test_usage() {
        let mut tile = RgbaImage::from_pixel(4, 4, Rgba([0, 0, 0, 0]));
        rounded_gradient(
            &mut tile,
            0.0,
            0.0,
            4.0,
            4.0,
            1.0,
            Rgba([10, 20, 30, 255]),
            Rgba([30, 20, 10, 255]),
        );
        let Rgba([top_red, _, top_blue, _]) = *tile.get_pixel(2, 0);
        let Rgba([bottom_red, _, bottom_blue, _]) = *tile.get_pixel(2, 3);
        assert!(top_red < bottom_red && top_blue > bottom_blue);
    }
}
