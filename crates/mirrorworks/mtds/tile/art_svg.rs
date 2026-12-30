use std::fmt::Write as _;
use std::io::Cursor;

use crate::battlefield;
use crate::{CardFace, Pictures};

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

pub fn art_svg(face: &CardFace, pictures: &Pictures, device_size: Option<(u32, u32)>) -> String {
    let band_x = battlefield::constants::BORDER_SIDE;
    let band_y = battlefield::constants::BORDER_TOP;
    let band_w = battlefield::constants::CARD_WIDTH
        - battlefield::constants::BORDER_SIDE
        - battlefield::constants::BORDER_SIDE;
    let art_x = band_x + battlefield::constants::ART_PADDING_X;
    let art_y = band_y + battlefield::constants::ART_PADDING_TOP;
    let art_w = battlefield::constants::ART_PADDING_X.mul_add(-2.0, band_w);
    let band_bottom = band_y + battlefield::constants::CARD_HEIGHT
        - battlefield::constants::BORDER_TOP
        - battlefield::constants::BORDER_BOTTOM;
    let art_h = band_bottom - battlefield::constants::ART_PADDING_BOTTOM - art_y;
    let dimensions = pictures.art_jpeg.as_ref().and_then(|bytes| {
        image::ImageReader::new(Cursor::new(bytes.as_slice()))
            .with_guessed_format()
            .ok()
            .and_then(|reader| reader.into_dimensions().ok())
    });
    let placed = device_size.and_then(|(device_w, device_h)| {
        let art = pictures.art_jpeg.as_ref()?;
        let target_w = device_w.checked_mul(120)?.div_ceil(140);
        let target_h = device_h.checked_mul(73)?.div_ceil(110);
        let png = CardFace::sized_art(art, target_w, target_h)?;
        let png_width =
            f32::from(u16::try_from(u32::from_be_bytes(png.get(16..20)?.try_into().ok()?)).ok()?);
        let png_height =
            f32::from(u16::try_from(u32::from_be_bytes(png.get(20..24)?.try_into().ok()?)).ok()?);
        let scale_x = f32::from(u16::try_from(device_w).ok()?) / battlefield::constants::CARD_WIDTH;
        let scale_y = f32::from(u16::try_from(device_h).ok()?) / battlefield::constants::CARD_HEIGHT;
        let image_w = png_width / scale_x;
        let image_h = png_height / scale_y;
        let image_x = (art_x.mul_add(scale_x, art_w.mul_add(scale_x, -png_width) * 0.5)).round() / scale_x;
        let image_y =
            (art_y.mul_add(scale_y, art_h.mul_add(scale_y, -png_height) * battlefield::constants::ART_FOCUS_Y))
                .round()
                / scale_y;
        Some(format!(
            "<image x=\"{image_x}\" y=\"{image_y}\" width=\"{image_w}\" height=\"{image_h}\" preserveAspectRatio=\"none\" style=\"image-rendering:crisp-edges\" xlink:href=\"card-art\" clip-path=\"url(#art-clip)\"/>"
        ))
    });
    let inner = placed.unwrap_or_else(|| if pictures.art_jpeg.is_some() {
        dimensions.map_or_else(
            || {
                format!(
                    "<image x=\"{art_x}\" y=\"{art_y}\" width=\"{art_w}\" height=\"{art_h}\" preserveAspectRatio=\"xMidYMid slice\" xlink:href=\"card-art\" clip-path=\"url(#art-clip)\"/>"
                )
            },
            |(image_w, image_h)| {
                let image_w = f32::from(u16::try_from(image_w).unwrap_or(u16::MAX));
                let image_h = f32::from(u16::try_from(image_h).unwrap_or(u16::MAX));
                let scale = (art_w / image_w).max(art_h / image_h);
                let scaled_w = image_w * scale;
                let scaled_h = image_h * scale;
                let image_x = (scaled_w - art_w).mul_add(-0.5, art_x);
                let image_y =
                    (scaled_h - art_h).mul_add(-battlefield::constants::ART_FOCUS_Y, art_y);
                format!(
                    "<image x=\"{image_x}\" y=\"{image_y}\" width=\"{scaled_w}\" height=\"{scaled_h}\" preserveAspectRatio=\"none\" xlink:href=\"card-art\" clip-path=\"url(#art-clip)\"/>"
                )
            },
        )
    } else {
        format!(
            "<rect x=\"{art_x}\" y=\"{art_y}\" width=\"{art_w}\" height=\"{art_h}\" rx=\"{}\" fill=\"{}\"/>",
            battlefield::constants::ART_RADIUS,
            battlefield::FrameColors::for_frame(face.frame).frame_bottom
        )
        });
    let mut out = inner;
    let _ = write!(
        out,
        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"1\"/>",
        art_x + 0.5,
        art_y + 0.5,
        art_w - 1.0,
        art_h - 1.0,
        (battlefield::constants::ART_RADIUS - 0.5).max(0.0),
        battlefield::constants::ART_BORDER
    );
    out
}

// no test_usage necessary
