use image::RgbaImage;

use crate::cards;
use crate::layout;

pub fn draw(face: &cards::FieldTileFace, width_px: u32, height_px: u32) -> Option<RgbaImage> {
    if width_px == 0 || height_px == 0 {
        return None;
    }
    let width = f32::from(u16::try_from(width_px).unwrap_or(u16::MAX));
    let height = f32::from(u16::try_from(height_px).unwrap_or(u16::MAX));
    let scale = width / layout::PREFERRED_FIELD_TILE_WIDTH;
    let inset = (cards::FIELD_PADDING_PX + cards::FIELD_RIM_PX) * scale;
    let inner_width = 2.0_f32.mul_add(-inset, width);
    let name_height = width * cards::FIELD_NAME_BAR_RATIO;
    let art_height = 2.0_f32.mul_add(-inset, height) - name_height;
    let corner_radius = width * cards::FIELD_FRAME_CORNER_RATIO;
    let rim = cards::FIELD_RIM_PX * scale;
    let mut tile = RgbaImage::new(width_px, height_px);
    face.draw_frame(&mut tile, width, height, corner_radius, rim);
    face.draw_name_bar(
        &mut tile,
        inset,
        inner_width,
        name_height,
        inner_width * cards::RIM_WIDTH_RATIO,
        width * cards::FIELD_NAME_TEXT_RATIO,
    );
    face.draw_art(&mut tile, inset, name_height, inner_width, art_height, rim);
    if !face.counter_labels.is_empty() {
        let art_x = i32::try_from(cards::TiltedImage::whole_number(inset)).unwrap_or(i32::MAX);
        let art_y = i32::try_from(cards::TiltedImage::whole_number(inset + name_height))
            .unwrap_or(i32::MAX);
        face.draw_counter_badge(&mut tile, art_x, art_y, inner_width, scale);
    }
    if let Some(text) = &face.power_toughness {
        let pt_width = width * cards::FIELD_PT_WIDTH_RATIO;
        let pt_height = width * cards::FIELD_PT_HEIGHT_RATIO;
        face.draw_pt(
            &mut tile,
            text,
            width - inset - pt_width,
            height - inset - pt_height,
            pt_width,
            pt_height,
            width * cards::PT_RADIUS_RATIO,
            rim,
            width * cards::FIELD_PT_TEXT_RATIO,
        );
    }
    cards::TileShape::mask_corners(&mut tile, width, height, corner_radius);
    Some(tile)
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
        eprintln!("cold draw of a 121x110 tile at 2x (242x220): {elapsed:?}");
        let Rgba([_, _, _, corner]) = *tile.get_pixel(0, 0);
        assert_eq!(corner, 0);
        let Rgba([_, _, _, centre]) = *tile.get_pixel(60, 55);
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
        let cyan = tile
            .pixels()
            .filter(|pixel| {
                let Rgba([red, green, blue, alpha]) = *pixel;
                *red < 40 && *green > 200 && *blue > 200 && *alpha > 200
            })
            .count();
        assert!(cyan > 10, "expected cyan counter text, got {cyan}");
    }
}
