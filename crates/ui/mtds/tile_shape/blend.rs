use image::{Rgba, RgbaImage};

use crate::cards;

pub fn blend(target: &mut RgbaImage, x: i32, y: i32, color: Rgba<u8>, coverage: f32) {
    if coverage <= 0.0 {
        return;
    }
    let x = u32::try_from(x).unwrap_or(0);
    let y = u32::try_from(y).unwrap_or(0);
    let Some(pixel) = target.get_pixel_mut_checked(x, y) else {
        return;
    };
    let Rgba([source_red, source_green, source_blue, source_alpha]) = color;
    let Rgba([target_red, target_green, target_blue, target_alpha]) = *pixel;
    let source_alpha = f32::from(source_alpha) * coverage / 255.0;
    let target_alpha = f32::from(target_alpha) / 255.0;
    let out_alpha = target_alpha.mul_add(1.0 - source_alpha, source_alpha);
    if out_alpha <= 0.0 {
        return;
    }
    let mix = |source: u8, target: u8| {
        let premultiplied = (f32::from(target) * target_alpha)
            .mul_add(1.0 - source_alpha, f32::from(source) * source_alpha);
        u8::try_from(cards::TiltedImage::whole_number(premultiplied / out_alpha)).unwrap_or(u8::MAX)
    };
    *pixel = Rgba([
        mix(source_red, target_red),
        mix(source_green, target_green),
        mix(source_blue, target_blue),
        u8::try_from(cards::TiltedImage::whole_number(out_alpha * 255.0)).unwrap_or(u8::MAX),
    ]);
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::blend;

    #[test]
    fn test_usage() {
        let mut tile = RgbaImage::from_pixel(2, 1, Rgba([200, 100, 50, 255]));
        blend(&mut tile, 0, 0, Rgba([0, 0, 0, 255]), 1.0);
        assert_eq!(*tile.get_pixel(0, 0), Rgba([0, 0, 0, 255]));
        blend(&mut tile, 1, 0, Rgba([255, 255, 255, 255]), 0.0);
        assert_eq!(*tile.get_pixel(1, 0), Rgba([200, 100, 50, 255]));
    }
}
