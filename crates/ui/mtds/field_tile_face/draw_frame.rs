use image::RgbaImage;

use crate::cards;

pub fn draw_frame(
    face: &cards::FieldTileFace,
    target: &mut RgbaImage,
    width: f32,
    height: f32,
    corner_radius: f32,
    rim: f32,
) {
    cards::TileShape::rounded_fill(
        target,
        0.0,
        0.0,
        width,
        height,
        corner_radius,
        cards::TileShape::rgb(cards::FRAME_FILL),
    );
    cards::TileShape::rounded_ring(
        target,
        0.0,
        0.0,
        width,
        height,
        corner_radius,
        rim,
        cards::TileShape::rgb(face.tint),
    );
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use crate::cards;
    use crate::testing::{CardPreviewState, card_snapshot_for_preview};

    use super::draw_frame;

    #[test]
    fn test_usage() {
        let face = cards::FieldTileFace::from(&card_snapshot_for_preview(
            CardPreviewState::UntappedGrizzlyBears,
        ));
        let mut tile = RgbaImage::from_pixel(20, 18, Rgba([0, 0, 0, 0]));
        draw_frame(&face, &mut tile, 20.0, 18.0, 1.4, 1.0);
        assert_eq!(*tile.get_pixel(10, 9), Rgba([17, 17, 17, 255]));
        assert_eq!(*tile.get_pixel(0, 0), Rgba([0, 0, 0, 0]));
    }
}
