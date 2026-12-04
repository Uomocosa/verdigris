use image::{Rgba, RgbaImage};
use swash::scale::image::Content;
use swash::scale::{Render, ScaleContext, Source};

use crate::cards;

pub fn draw_line(
    target: &mut RgbaImage,
    text: &str,
    font_bytes: &'static [u8],
    size_px: f32,
    weight: f32,
    color: Rgba<u8>,
    left: f32,
    centre_y: f32,
    max_width: f32,
) -> Option<f32> {
    let font = swash::FontRef::from_index(font_bytes, 0)?;
    let metrics = font.metrics(&[]).scale(size_px);
    let glyph_metrics = font.glyph_metrics(&[]);
    let advance_scale = size_px / f32::from(metrics.units_per_em);
    let mut context = ScaleContext::new();
    let mut scaler = context.builder(font).size(size_px).variations([("wght", weight)]).build();
    let renderer = Render::new(&[Source::Outline]);
    let baseline = (metrics.ascent - metrics.descent).mul_add(0.5, centre_y);
    let whole_coordinate = |value: f32| {
        let magnitude = cards::TiltedImage::whole_number(value.abs() + 1.0).saturating_sub(1);
        let signed = i32::try_from(magnitude).unwrap_or(i32::MAX);
        if value.is_sign_negative() {
            signed.saturating_neg()
        } else {
            signed
        }
    };
    let mut pen_x = left;
    for character in text.chars() {
        let glyph = font.charmap().map(character);
        let advance = glyph_metrics.advance_width(glyph) * advance_scale;
        if advance > max_width - (pen_x - left) {
            break;
        }
        let mask_image =
            renderer.render(&mut scaler, glyph).filter(|image| image.content == Content::Mask);
        if let Some(glyph_image) = mask_image {
            let placement = glyph_image.placement;
            let stride = usize::try_from(placement.width).ok().filter(|stride| *stride > 0);
            if let Some(stride) = stride {
                for (row, strip) in glyph_image.data.chunks_exact(stride).enumerate() {
                    let Some(row_px) = u32::try_from(row).ok() else {
                        continue;
                    };
                    for (column, alpha) in strip.iter().enumerate() {
                        let Some(column_px) = u32::try_from(column).ok() else {
                            continue;
                        };
                        let x = pen_x
                            + f32::from(i16::try_from(placement.left).unwrap_or(i16::MAX))
                            + f32::from(u16::try_from(column_px).unwrap_or(u16::MAX));
                        let y = baseline
                            - f32::from(i16::try_from(placement.top).unwrap_or(i16::MAX))
                            + f32::from(u16::try_from(row_px).unwrap_or(u16::MAX));
                        let coverage = f32::from(*alpha) / 255.0;
                        cards::TileShape::blend(
                            target,
                            whole_coordinate(x),
                            whole_coordinate(y),
                            color,
                            coverage,
                        );
                    }
                }
            }
        }
        pen_x += advance;
    }
    Some(pen_x - left)
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::draw_line;

    const CINZEL: &[u8] = include_bytes!("../../assets/fonts/Cinzel.ttf");

    #[test]
    fn test_usage() {
        let mut tile = RgbaImage::from_pixel(100, 20, Rgba([0, 0, 0, 0]));
        let width = draw_line(
            &mut tile,
            "Grizzly Bears",
            CINZEL,
            11.0,
            400.0,
            Rgba([10, 20, 30, 255]),
            2.0,
            10.0,
            90.0,
        )
        .expect("Cinzel renders the name");
        assert!(width > 20.0);
        assert!(tile.pixels().any(|pixel| pixel.0[3] > 0));
    }
}
