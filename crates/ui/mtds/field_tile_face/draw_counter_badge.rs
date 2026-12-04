use image::{Rgba, RgbaImage};

use crate::cards;

const INTER: &[u8] = include_bytes!("../../assets/fonts/Inter.ttf");

pub fn draw_counter_badge(
    face: &cards::FieldTileFace,
    target: &mut RgbaImage,
    art_x: i32,
    art_y: i32,
    inner_width: f32,
    scale: f32,
) {
    let text = face
        .counter_labels
        .iter()
        .map(|counter| format!("{} ×{}", counter.label, counter.amount))
        .collect::<Vec<_>>()
        .join(", ");
    let text_size = cards::CARD_REFERENCE_WIDTH * scale * cards::COUNTER_TEXT_RATIO;
    let mut scratch = RgbaImage::new(256, 32);
    let _ = cards::TileText::draw_line(
        &mut scratch,
        &text,
        INTER,
        text_size,
        700.0,
        Rgba([0, 255, 255, 255]),
        0.0,
        16.0,
        240.0,
    );
    let mut bounds: Option<(u32, u32, u32, u32)> = None;
    for (x, y, pixel) in scratch.enumerate_pixels() {
        let Rgba([_, _, _, alpha]) = *pixel;
        if alpha == 0 {
            continue;
        }
        bounds = Some(match bounds {
            Some((left, top, right, bottom)) => {
                (left.min(x), top.min(y), right.max(x), bottom.max(y))
            }
            None => (x, y, x, y),
        });
    }
    let Some((left, top, right, bottom)) = bounds else {
        return;
    };
    let plate_width = right
        .saturating_sub(left)
        .saturating_add(1)
        .saturating_add(cards::TiltedImage::whole_number(8.0 * scale));
    let plate_height = bottom
        .saturating_sub(top)
        .saturating_add(1)
        .saturating_add(cards::TiltedImage::whole_number(4.0 * scale));
    let plate_right = 2.0_f32.mul_add(
        scale,
        f32::from(u16::try_from(plate_width).unwrap_or(u16::MAX)),
    );
    let plate_x = art_x
        .saturating_add(
            i32::try_from(cards::TiltedImage::whole_number(inner_width)).unwrap_or(i32::MAX),
        )
        .saturating_sub(
            i32::try_from(cards::TiltedImage::whole_number(plate_right)).unwrap_or(i32::MAX),
        );
    let plate_y = art_y.saturating_add(
        i32::try_from(cards::TiltedImage::whole_number(2.0 * scale)).unwrap_or(i32::MAX),
    );
    let plate_inset_x =
        i32::try_from(cards::TiltedImage::whole_number(4.0 * scale)).unwrap_or(i32::MAX);
    let plate_inset_y =
        i32::try_from(cards::TiltedImage::whole_number(2.0 * scale)).unwrap_or(i32::MAX);
    let plate_color = cards::COUNTER_PLATE;
    let plate = Rgba([
        u8::try_from((plate_color >> 24) & 0xff).unwrap_or(u8::MAX),
        u8::try_from((plate_color >> 16) & 0xff).unwrap_or(u8::MAX),
        u8::try_from((plate_color >> 8) & 0xff).unwrap_or(u8::MAX),
        u8::try_from(plate_color & 0xff).unwrap_or(u8::MAX),
    ]);
    cards::TileShape::rounded_fill(
        target,
        f32::from(i16::try_from(plate_x).unwrap_or(i16::MAX)),
        f32::from(i16::try_from(plate_y).unwrap_or(i16::MAX)),
        f32::from(u16::try_from(plate_width).unwrap_or(u16::MAX)),
        f32::from(u16::try_from(plate_height).unwrap_or(u16::MAX)),
        4.0 * scale,
        plate,
    );
    for (x, y, pixel) in scratch.enumerate_pixels() {
        let Rgba([_, _, _, alpha]) = *pixel;
        if alpha == 0 {
            continue;
        }
        let target_x = plate_x
            .saturating_add(plate_inset_x)
            .saturating_add(i32::try_from(x.saturating_sub(left)).unwrap_or(i32::MAX));
        let target_y = plate_y
            .saturating_add(plate_inset_y)
            .saturating_add(i32::try_from(y.saturating_sub(top)).unwrap_or(i32::MAX));
        cards::TileShape::blend(target, target_x, target_y, *pixel, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::PLUS_ONE_PLUS_ONE;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::cards;
    use crate::testing::PreviewCard;

    use super::draw_counter_badge;

    #[test]
    fn test_usage() {
        let face = cards::FieldTileFace::from(
            &PreviewCard::new((GRIZZLY_BEARS.definition)())
                .with_counter(PLUS_ONE_PLUS_ONE, 2)
                .build(),
        );
        let mut tile = image::RgbaImage::from_pixel(120, 100, image::Rgba([0, 0, 0, 0]));
        draw_counter_badge(&face, &mut tile, 3, 22, 110.0, 1.0);
        assert!(tile.pixels().any(|pixel| {
            let image::Rgba([red, green, blue, _]) = *pixel;
            red < 40 && green > 200 && blue > 200
        }));
    }
}
