use crate::full;
use crate::{CardFace, Pictures};

const _: () = assert!(
    full::constants::ART_BORDER_WIDTH.mul_add(-2.0, full::constants::ART_WIDTH).to_bits()
        == 628.0_f32.to_bits()
);
const _: () = assert!(
    full::constants::ART_BORDER_WIDTH.mul_add(-2.0, full::constants::ART_HEIGHT).to_bits()
        == 459.0_f32.to_bits()
);

pub fn art_svg(face: &CardFace, pictures: &Pictures, device_size: Option<(u32, u32)>) -> String {
    let border = full::constants::ART_BORDER_WIDTH;
    let inner_x = full::constants::ART_X + border;
    let inner_y = full::constants::ART_Y + border;
    let inner_w = border.mul_add(-2.0, full::constants::ART_WIDTH);
    let inner_h = border.mul_add(-2.0, full::constants::ART_HEIGHT);
    let stroke_x = border.mul_add(0.5, full::constants::ART_X);
    let stroke_y = border.mul_add(0.5, full::constants::ART_Y);
    let placed = device_size.and_then(|(device_w, device_h)| {
        let art = pictures.art_jpeg.as_ref()?;
        let target_w = device_w.checked_mul(628)?.div_ceil(744);
        let target_h = device_h.checked_mul(459)?.div_ceil(1040);
        let png = CardFace::sized_art(art, target_w, target_h)?;
        let png_width =
            f32::from(u16::try_from(u32::from_be_bytes(png.get(16..20)?.try_into().ok()?)).ok()?);
        let png_height =
            f32::from(u16::try_from(u32::from_be_bytes(png.get(20..24)?.try_into().ok()?)).ok()?);
        let scale_x = f32::from(u16::try_from(device_w).ok()?) / full::constants::CARD_WIDTH;
        let scale_y = f32::from(u16::try_from(device_h).ok()?) / full::constants::CARD_HEIGHT;
        let image_w = png_width / scale_x;
        let image_h = png_height / scale_y;
        let image_x = (inner_x.mul_add(scale_x, inner_w.mul_add(scale_x, -png_width) * 0.5)).round() / scale_x;
        let image_y = (inner_y.mul_add(scale_y, inner_h.mul_add(scale_y, -png_height) * 0.5)).round() / scale_y;
        Some(format!(
            "<image x=\"{image_x}\" y=\"{image_y}\" width=\"{image_w}\" height=\"{image_h}\" preserveAspectRatio=\"none\" style=\"image-rendering:crisp-edges\" xlink:href=\"card-art\" clip-path=\"url(#art-clip)\"/>"
        ))
    });
    let image = placed.unwrap_or_else(|| if pictures.art_jpeg.is_some() {
        format!(
            "<image x=\"{inner_x}\" y=\"{inner_y}\" width=\"{inner_w}\" height=\"{inner_h}\" preserveAspectRatio=\"xMidYMid slice\" xlink:href=\"card-art\" clip-path=\"url(#art-clip)\"/>"
        )
    } else {
        let colors = full::FrameColors::for_frame(face.frame);
        format!(
            "<rect x=\"{inner_x}\" y=\"{inner_y}\" width=\"{inner_w}\" height=\"{inner_h}\" fill=\"{}\"/>",
            colors.field
        )
        });
    format!(
        "{image}<rect x=\"{stroke_x}\" y=\"{stroke_y}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#0c0a0a\" stroke-width=\"3\"/>",
        full::constants::ART_WIDTH - border,
        full::constants::ART_HEIGHT - border,
    )
}

// no test_usage necessary
