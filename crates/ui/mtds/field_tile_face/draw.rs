use std::sync::Arc;

use image::RgbaImage;

use crate::cards;
use crate::layout;

pub fn draw(face: &cards::FieldTileFace, width_px: u32, height_px: u32) -> Option<RgbaImage> {
    if width_px == 0 || height_px == 0 {
        return None;
    }
    let art_bytes = std::fs::read(&face.art_path).ok().map(Arc::new);
    let options = face.svg_options(art_bytes.clone().unwrap_or_else(|| Arc::new(Vec::new())));
    let counter_text = face
        .counter_labels
        .iter()
        .map(|counter| format!("{} ×{}", counter.label, counter.amount))
        .collect::<Vec<_>>()
        .join(", ");
    let counter_size = cards::CARD_REFERENCE_WIDTH * cards::COUNTER_TEXT_RATIO;
    let (counter_width, counter_height) =
        cards::FieldTileFace::measure_text(&counter_text, counter_size, 700, &options)
            .unwrap_or((0.0, counter_size));
    let svg = face.tile_svg(art_bytes.is_some(), counter_width, counter_height);
    let tree = usvg::Tree::from_str(&svg, &options).ok()?;
    let mut pixmap = tiny_skia::Pixmap::new(width_px, height_px)?;
    let scale_x =
        f32::from(u16::try_from(width_px).unwrap_or(u16::MAX)) / layout::PREFERRED_FIELD_TILE_WIDTH;
    let scale_y = f32::from(u16::try_from(height_px).unwrap_or(u16::MAX))
        / layout::PREFERRED_FIELD_TILE_HEIGHT;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale_x, scale_y),
        &mut pixmap.as_mut(),
    );
    RgbaImage::from_raw(width_px, height_px, pixmap.data().to_vec())
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use image::Rgba;

    use verdigris_rule_engine::PLUS_ONE_PLUS_ONE;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::cards;
    use crate::testing::PreviewCard;

    use super::draw;

    #[test]
    fn test_usage() {
        let card = PreviewCard::new((GRIZZLY_BEARS.definition)()).build();
        let face = cards::FieldTileFace::from(&card);
        let started = Instant::now();
        let tile = draw(&face, 242, 220).expect("drawn tile");
        let elapsed = started.elapsed();
        assert_eq!(tile.dimensions(), (242, 220));
        eprintln!("cold resvg draw of a 121x110 tile at 2x (242x220): {elapsed:?}");
        let Rgba([_, _, _, corner]) = *tile.get_pixel(0, 0);
        assert_eq!(corner, 0);
        let Rgba([_, _, _, centre]) = *tile.get_pixel(120, 110);
        assert_eq!(centre, 255);
    }

    #[test]
    fn name_bar_has_ink_pixels() {
        let card = PreviewCard::new((GRIZZLY_BEARS.definition)()).build();
        let face = cards::FieldTileFace::from(&card);
        let tile = draw(&face, 121, 110).expect("drawn tile");
        let ink = (0..18)
            .flat_map(|row| (4..110).map(move |column| (column, row)))
            .filter(|(x, y)| {
                let Rgba([red, green, blue, alpha]) = *tile.get_pixel(*x, *y);
                alpha == 255 && red < 90 && green < 90 && blue < 90
            })
            .count();
        assert!(ink > 20, "expected dark name glyph pixels, got {ink}");
    }

    #[test]
    fn buffed_tile_draws_counter_and_blue_pt_text() {
        let card = PreviewCard::new((GRIZZLY_BEARS.definition)())
            .with_counter(PLUS_ONE_PLUS_ONE, 2)
            .with_current_power_toughness(4, 4)
            .build();
        let face = cards::FieldTileFace::from(&card);
        let tile = draw(&face, 121, 110).expect("buffed tile");
        let white = tile
            .pixels()
            .filter(|pixel| {
                let Rgba([red, green, blue, alpha]) = *pixel;
                *red > 200 && *green > 200 && *blue > 200 && *alpha > 200
            })
            .count();
        let blue = tile
            .pixels()
            .filter(|pixel| {
                let Rgba([red, green, blue, alpha]) = *pixel;
                *red < 80 && *green < 130 && *blue > 150 && *alpha > 200
            })
            .count();
        assert!(white > 10, "expected white counter text, got {white}");
        assert!(blue > 10, "expected blue buffed P/T text, got {blue}");
    }
}
