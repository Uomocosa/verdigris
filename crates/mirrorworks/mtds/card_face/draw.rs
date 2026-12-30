use image::RgbaImage;

use crate::battlefield;
use crate::full;
use crate::{CardFace, Pictures, Shape};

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
    full::constants::ART_BORDER_WIDTH.mul_add(-2.0, full::constants::ART_WIDTH).to_bits()
        == 628.0_f32.to_bits()
);
const _: () = assert!(
    full::constants::ART_BORDER_WIDTH.mul_add(-2.0, full::constants::ART_HEIGHT).to_bits()
        == 459.0_f32.to_bits()
);

pub fn draw(
    face: &CardFace,
    shape: Shape,
    width_px: u32,
    pictures: &Pictures,
) -> Option<RgbaImage> {
    if width_px == 0 {
        return None;
    }
    let (units_w, units_h) = shape.units_px();
    let height_px =
        width_px.checked_mul(units_h)?.checked_add(units_w / 2)?.checked_div(units_w)?;
    if height_px == 0 {
        return None;
    }
    let (art_w, art_h) = match shape {
        Shape::Battlefield => (120_u32, 73_u32),
        Shape::Full => (628_u32, 459_u32),
    };
    let art_size = match (
        width_px.checked_mul(art_w).map(|value| value.div_ceil(units_w)),
        height_px.checked_mul(art_h).map(|value| value.div_ceil(units_h)),
    ) {
        (Some(target_w), Some(target_h)) if target_w > 0 && target_h > 0 => {
            Some((target_w, target_h))
        }
        _ => None,
    };
    let svg = face.svg(shape, pictures);
    let options = CardFace::svg_options(pictures, art_size);
    let tree = usvg::Tree::from_str(&svg, &options).ok()?;
    let mut pixmap = tiny_skia::Pixmap::new(width_px, height_px)?;
    let width_units = f32::from(u16::try_from(width_px).ok()?);
    let (canvas_w, canvas_h) = shape.units();
    let scale_x = width_units / canvas_w;
    let scale_y = f32::from(u16::try_from(height_px).ok()?) / canvas_h;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale_x, scale_y),
        &mut pixmap.as_mut(),
    );
    let _ = CardFace::overlay_art(&mut pixmap, face, shape, pictures, width_px, height_px);
    RgbaImage::from_raw(width_px, height_px, pixmap.data().to_vec())
}

// no test_usage necessary
