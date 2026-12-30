use crate::battlefield;
use crate::full;
use crate::{CardFace, Pictures, Shape};

const _: () = assert!(
    battlefield::constants::BORDER_SIDE
        .mul_add(1.0, battlefield::constants::ART_PADDING_X)
        .to_bits()
        == 10.0_f32.to_bits()
);
const _: () = assert!(
    battlefield::constants::BORDER_TOP
        .mul_add(1.0, battlefield::constants::ART_PADDING_TOP)
        .to_bits()
        == 24.0_f32.to_bits()
);
const _: () = assert!(
    battlefield::constants::ART_PADDING_X
        .mul_add(
            -2.0,
            battlefield::constants::BORDER_SIDE.mul_add(-2.0, battlefield::constants::CARD_WIDTH)
        )
        .to_bits()
        == 120.0_f32.to_bits()
);
const _: () = assert!(
    (battlefield::constants::CARD_HEIGHT
        - battlefield::constants::BORDER_BOTTOM
        - battlefield::constants::ART_PADDING_BOTTOM
        - (battlefield::constants::BORDER_TOP + battlefield::constants::ART_PADDING_TOP))
        .to_bits()
        == 73.0_f32.to_bits()
);
const _: () = assert!(
    full::constants::ART_X.mul_add(1.0, full::constants::ART_BORDER_WIDTH).to_bits()
        == 58.0_f32.to_bits()
);
const _: () = assert!(
    full::constants::ART_Y.mul_add(1.0, full::constants::ART_BORDER_WIDTH).to_bits()
        == 118.0_f32.to_bits()
);
const _: () = assert!(
    full::constants::ART_BORDER_WIDTH.mul_add(-2.0, full::constants::ART_WIDTH).to_bits()
        == 628.0_f32.to_bits()
);
const _: () = assert!(
    full::constants::ART_BORDER_WIDTH.mul_add(-2.0, full::constants::ART_HEIGHT).to_bits()
        == 459.0_f32.to_bits()
);

pub fn overlay_art(
    pixmap: &mut tiny_skia::Pixmap,
    face: &CardFace,
    shape: Shape,
    pictures: &Pictures,
    width_px: u32,
    height_px: u32,
) -> bool {
    if face.is_tapped && shape == Shape::Battlefield {
        return false;
    }
    let Some(art) = pictures.art_jpeg.as_ref() else {
        return false;
    };
    let (units_w, units_h, art_x, art_y, art_w, art_h, focus_x, focus_y) = match shape {
        Shape::Battlefield => (
            140_i64,
            110_i64,
            10_i64,
            24_i64,
            120_i64,
            73_i64,
            (1_i64, 2_i64),
            (3_i64, 10_i64),
        ),
        Shape::Full => (
            744_i64,
            1040_i64,
            58_i64,
            118_i64,
            628_i64,
            459_i64,
            (1_i64, 2_i64),
            (1_i64, 2_i64),
        ),
    };
    let (width, height) = (i64::from(width_px), i64::from(height_px));
    let target_w = u32::try_from(
        art_w.saturating_mul(width).saturating_add(units_w.saturating_sub(1)).div_euclid(units_w),
    )
    .ok();
    let target_h = u32::try_from(
        art_h.saturating_mul(height).saturating_add(units_h.saturating_sub(1)).div_euclid(units_h),
    )
    .ok();
    let png = target_w
        .zip(target_h)
        .and_then(|(target_w, target_h)| CardFace::sized_art(art, target_w, target_h));
    let Some(png) = png else {
        return false;
    };
    let Some(source) = tiny_skia::Pixmap::decode_png(&png).ok() else {
        return false;
    };
    let (source_w, source_h) = (i64::from(source.width()), i64::from(source.height()));
    let clip_left = CardFace::round_div(art_x.saturating_mul(width), units_w);
    let clip_right =
        CardFace::round_div(art_x.saturating_add(art_w).saturating_mul(width), units_w);
    let clip_top = CardFace::round_div(art_y.saturating_mul(height), units_h);
    let clip_bottom =
        CardFace::round_div(art_y.saturating_add(art_h).saturating_mul(height), units_h);
    let (focus_num_x, focus_den_x) = focus_x;
    let (focus_num_y, focus_den_y) = focus_y;
    let paste_x = CardFace::round_div(
        width
            .saturating_mul(
                focus_den_x.saturating_mul(art_x).saturating_add(focus_num_x.saturating_mul(art_w)),
            )
            .saturating_sub(focus_num_x.saturating_mul(source_w).saturating_mul(units_w)),
        focus_den_x.saturating_mul(units_w),
    );
    let paste_y = CardFace::round_div(
        height
            .saturating_mul(
                focus_den_y.saturating_mul(art_y).saturating_add(focus_num_y.saturating_mul(art_h)),
            )
            .saturating_sub(focus_num_y.saturating_mul(source_h).saturating_mul(units_h)),
        focus_den_y.saturating_mul(units_h),
    );
    let corners = match shape {
        Shape::Battlefield => {
            let (scale_x, scale_y) = (
                f32::from(u16::try_from(width_px).ok().unwrap_or(u16::MAX)) / 140.0,
                f32::from(u16::try_from(height_px).ok().unwrap_or(u16::MAX)) / 110.0,
            );
            let to_f32 = |value: i64| f32::from(u16::try_from(value).unwrap_or(u16::MAX));
            Some((
                to_f32(art_x) * scale_x,
                to_f32(art_y) * scale_y,
                to_f32(art_x.saturating_add(art_w)) * scale_x,
                to_f32(art_y.saturating_add(art_h)) * scale_y,
                battlefield::constants::ART_RADIUS * scale_x,
                battlefield::constants::ART_RADIUS * scale_y,
            ))
        }
        Shape::Full => None,
    };
    CardFace::paste_rows(
        pixmap,
        &source,
        paste_x,
        paste_y,
        clip_left,
        clip_top,
        clip_right,
        clip_bottom,
        corners,
    )
}

// no test_usage necessary
