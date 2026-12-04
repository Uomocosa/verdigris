use image::{RgbaImage, imageops};

use crate::cards;

pub fn draw_art(
    face: &cards::FieldTileFace,
    target: &mut RgbaImage,
    inset: f32,
    name_height: f32,
    inner_width: f32,
    art_height: f32,
    rim: f32,
) {
    let art_x = i32::try_from(cards::TiltedImage::whole_number(inset)).unwrap_or(i32::MAX);
    let art_y =
        i32::try_from(cards::TiltedImage::whole_number(inset + name_height)).unwrap_or(i32::MAX);
    let art_width = cards::TiltedImage::whole_number(inner_width);
    let art_height_px = cards::TiltedImage::whole_number(art_height);
    let Ok(source) = image::open(&face.art_path) else {
        cards::TileShape::rounded_fill(
            target,
            inset,
            inset + name_height,
            inner_width,
            art_height,
            rim,
            cards::TileShape::rgb(face.tint),
        );
        return;
    };
    let source = source.to_rgba8();
    let (source_width, source_height) = source.dimensions();
    let source_aspect = f32::from(u16::try_from(source_width).unwrap_or(u16::MAX))
        / f32::from(u16::try_from(source_height).unwrap_or(u16::MAX));
    let target_aspect = inner_width / art_height;
    let (crop_width, crop_height) = if source_aspect > target_aspect {
        (
            cards::TiltedImage::whole_number(
                f32::from(u16::try_from(source_height).unwrap_or(u16::MAX)) * target_aspect,
            )
            .min(source_width),
            source_height,
        )
    } else {
        (
            source_width,
            cards::TiltedImage::whole_number(
                f32::from(u16::try_from(source_width).unwrap_or(u16::MAX)) / target_aspect,
            )
            .min(source_height),
        )
    };
    if crop_width == 0 || crop_height == 0 || art_width == 0 || art_height_px == 0 {
        return;
    }
    let crop_x = source_width.saturating_sub(crop_width) / 2;
    let crop_y = source_height.saturating_sub(crop_height) / 2;
    let cropped = imageops::crop_imm(&source, crop_x, crop_y, crop_width, crop_height);
    let fitted = imageops::resize(
        &cropped.to_image(),
        art_width,
        art_height_px,
        imageops::FilterType::Triangle,
    );
    cards::TileShape::cover_art(target, &fitted, art_x, art_y, rim);
}

#[cfg(test)]
mod tests {
    use image::RgbaImage;

    use crate::cards;
    use crate::testing::{CardPreviewState, card_snapshot_for_preview};

    use super::draw_art;

    #[test]
    fn test_usage() {
        let face = cards::FieldTileFace::from(&card_snapshot_for_preview(
            CardPreviewState::UntappedGrizzlyBears,
        ));
        let mut tile = RgbaImage::new(120, 100);
        draw_art(&face, &mut tile, 3.0, 18.7, 110.0, 75.5, 1.1);
        assert!(tile.pixels().any(|pixel| pixel.0[3] > 0));
    }
}
