use std::sync::Arc;

use image::{Rgba, RgbaImage};

use crate::cards;
use crate::views::{CARD_GLOW_BLUR, PLAYABLE_GLOW};

pub fn shadow_canvas(source_image: &RgbaImage, playable: bool) -> Option<Arc<RgbaImage>> {
    let index_of = |x: usize, y: usize, width: usize| {
        y.checked_mul(width).and_then(|row| row.checked_add(x)).unwrap_or(usize::MAX)
    };
    let byte_of = |value: f32| {
        u8::try_from(cards::TiltedImage::whole_number(value.clamp(0.0, 255.0))).unwrap_or(u8::MAX)
    };
    let (source_width, source_height) = source_image.dimensions();
    if source_width == 0 || source_height == 0 {
        None
    } else {
        let unit = f32::from(u16::try_from(source_width).unwrap_or(u16::MAX)) / 140.0;
        let pad = cards::TiltedImage::whole_number((28.0_f32 * unit).ceil());
        let canvas_width = source_width.saturating_add(pad.saturating_mul(2));
        let canvas_height = source_height.saturating_add(pad.saturating_mul(2));
        let width_usize = usize::try_from(canvas_width).unwrap_or(usize::MAX);
        let height_usize = usize::try_from(canvas_height).unwrap_or(usize::MAX);
        let pixel_count = width_usize.saturating_mul(height_usize);
        let mut layers: Vec<([f32; 3], f32, f32, f32)> = Vec::new();
        if playable {
            let red = f32::from(u8::try_from((PLAYABLE_GLOW >> 24) & 0xff).unwrap_or(u8::MAX));
            let green = f32::from(u8::try_from((PLAYABLE_GLOW >> 16) & 0xff).unwrap_or(u8::MAX));
            let blue = f32::from(u8::try_from((PLAYABLE_GLOW >> 8) & 0xff).unwrap_or(u8::MAX));
            let alpha = f32::from(u8::try_from(PLAYABLE_GLOW & 0xff).unwrap_or(u8::MAX)) / 255.0;
            layers.push((
                [red / 255.0, green / 255.0, blue / 255.0],
                alpha,
                CARD_GLOW_BLUR,
                0.0,
            ));
        }
        layers.push(([0.0, 0.0, 0.0], 0.53, 14.0, 7.0));
        layers.push(([0.0, 0.0, 0.0], 0.73, 2.0, 1.0));
        let mut canvas = vec![[0.0_f32; 4]; pixel_count];
        for (rgb, layer_alpha_scale, blur_design, offset_y_design) in &layers {
            let offset_y = cards::TiltedImage::whole_number(offset_y_design * unit);
            let mut shifted = vec![0.0_f32; pixel_count];
            for (source_x, source_y, pixel) in source_image.enumerate_pixels() {
                let Rgba([_, _, _, alpha_byte]) = *pixel;
                let target_x = usize::try_from(source_x.saturating_add(pad)).unwrap_or(usize::MAX);
                let target_y =
                    usize::try_from(source_y.saturating_add(pad).saturating_add(offset_y))
                        .unwrap_or(usize::MAX);
                if let Some(slot) = shifted.get_mut(index_of(target_x, target_y, width_usize)) {
                    *slot = f32::from(alpha_byte) / 255.0 * layer_alpha_scale;
                }
            }
            let radius =
                usize::try_from(cards::TiltedImage::whole_number(blur_design * unit)).unwrap_or(0);
            let blurred =
                cards::TiltedImage::shadow_blur(&shifted, width_usize, height_usize, radius);
            for (pixel, layer_alpha) in canvas.iter_mut().zip(&blurred) {
                let layer_alpha = layer_alpha.clamp(0.0, 1.0);
                if layer_alpha > 0.0 {
                    let below = pixel[3] * (1.0 - layer_alpha);
                    let out_alpha = layer_alpha + below;
                    if out_alpha > 0.0 {
                        for (value, layer_colour) in
                            pixel.iter_mut().take(3).zip(rgb.iter().copied())
                        {
                            *value = layer_colour.mul_add(layer_alpha, *value * below) / out_alpha;
                        }
                    }
                    pixel[3] = out_alpha;
                }
            }
        }
        let mut image = RgbaImage::new(canvas_width, canvas_height);
        for (x, y, pixel) in image.enumerate_pixels_mut() {
            let cell = canvas
                .get(index_of(
                    usize::try_from(x).unwrap_or(usize::MAX),
                    usize::try_from(y).unwrap_or(usize::MAX),
                    width_usize,
                ))
                .copied()
                .unwrap_or([0.0; 4]);
            *pixel = Rgba([
                byte_of(cell[0] * 255.0),
                byte_of(cell[1] * 255.0),
                byte_of(cell[2] * 255.0),
                byte_of(cell[3] * 255.0),
            ]);
        }
        Some(Arc::new(image))
    }
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::shadow_canvas;

    #[test]
    fn test_usage() {
        let source = RgbaImage::from_pixel(140, 110, Rgba([200, 30, 30, 255]));
        let canvas = shadow_canvas(&source, false).expect("shadow canvas");
        assert!(canvas.width() > 140);
        assert!(canvas.height() > 110);
    }
}
