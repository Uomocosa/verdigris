use image::RgbaImage;

use crate::{CardFace, Pictures, Shape};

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
    let svg = face.svg(shape, pictures);
    let options = CardFace::svg_options(pictures);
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
    RgbaImage::from_raw(width_px, height_px, pixmap.data().to_vec())
}

// no test_usage necessary
