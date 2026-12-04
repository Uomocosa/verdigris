use image::RgbaImage;

use crate::cards;

const CINZEL: &[u8] = include_bytes!("../../assets/fonts/Cinzel.ttf");

pub fn draw_name_bar(
    face: &cards::FieldTileFace,
    target: &mut RgbaImage,
    inset: f32,
    inner_width: f32,
    name_height: f32,
    bar_border: f32,
    text_size: f32,
) {
    let radius = name_height * 0.5;
    cards::TileShape::rounded_gradient(
        target,
        inset,
        inset,
        inner_width,
        name_height,
        radius,
        cards::TileShape::rgb(cards::PARCHMENT_FROM),
        cards::TileShape::rgb(cards::PARCHMENT_TO),
    );
    cards::TileShape::rounded_ring(
        target,
        inset,
        inset,
        inner_width,
        name_height,
        radius,
        bar_border,
        cards::TileShape::rgb(face.tint),
    );
    let left = inner_width.mul_add(0.04, inset + bar_border);
    let name_width =
        inner_width.mul_add(-0.015, inner_width.mul_add(-0.04, inner_width - bar_border));
    let _ = cards::TileText::draw_line(
        target,
        &face.name,
        CINZEL,
        text_size,
        400.0,
        cards::TileShape::rgb(cards::INK),
        left,
        name_height.mul_add(0.5, inset),
        name_width,
    );
}

#[cfg(test)]
mod tests {
    use image::RgbaImage;

    use crate::cards;
    use crate::testing::{CardPreviewState, card_snapshot_for_preview};

    use super::draw_name_bar;

    #[test]
    fn test_usage() {
        let face = cards::FieldTileFace::from(&card_snapshot_for_preview(
            CardPreviewState::UntappedGrizzlyBears,
        ));
        let mut tile = RgbaImage::new(120, 30);
        draw_name_bar(&face, &mut tile, 3.0, 110.0, 18.7, 1.1, 11.0);
        assert!(tile.pixels().any(|pixel| pixel.0[3] > 0));
    }
}
