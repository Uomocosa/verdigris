use image::RgbaImage;

use crate::cards;

const INTER: &[u8] = include_bytes!("../../assets/fonts/Inter.ttf");

pub fn draw_pt(
    face: &cards::FieldTileFace,
    target: &mut RgbaImage,
    text: &str,
    x: f32,
    y: f32,
    box_width: f32,
    box_height: f32,
    radius: f32,
    rim: f32,
    text_size: f32,
) {
    cards::TileShape::rounded_fill(
        target,
        x,
        y,
        box_width,
        box_height,
        radius,
        cards::TileShape::rgb(cards::PARCHMENT_FROM),
    );
    cards::TileShape::rounded_ring(
        target,
        x,
        y,
        box_width,
        box_height,
        radius,
        rim,
        cards::TileShape::rgb(cards::FRAME_FILL),
    );
    let _ = cards::TileText::draw_line(
        target,
        text,
        INTER,
        text_size,
        700.0,
        cards::TileShape::rgb(face.power_toughness_color),
        x + rim,
        box_height.mul_add(0.5, y),
        box_width - rim - rim,
    );
}

#[cfg(test)]
mod tests {
    use image::RgbaImage;

    use crate::cards;
    use crate::testing::{CardPreviewState, card_snapshot_for_preview};

    use super::draw_pt;

    #[test]
    fn test_usage() {
        let face = cards::FieldTileFace::from(&card_snapshot_for_preview(
            CardPreviewState::UntappedGrizzlyBears,
        ));
        let mut tile = RgbaImage::new(80, 40);
        draw_pt(
            &face, &mut tile, "2/2", 5.0, 5.0, 38.0, 20.0, 3.0, 1.0, 13.2,
        );
        assert!(tile.pixels().any(|pixel| pixel.0[3] > 0));
    }
}
