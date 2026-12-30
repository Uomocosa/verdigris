use crate::full;
use crate::{CardFace, Pictures};

pub fn art_svg(face: &CardFace, pictures: &Pictures) -> String {
    let border = full::constants::ART_BORDER_WIDTH;
    let inner_x = full::constants::ART_X + border;
    let inner_y = full::constants::ART_Y + border;
    let inner_w = border.mul_add(-2.0, full::constants::ART_WIDTH);
    let inner_h = border.mul_add(-2.0, full::constants::ART_HEIGHT);
    let stroke_x = border.mul_add(0.5, full::constants::ART_X);
    let stroke_y = border.mul_add(0.5, full::constants::ART_Y);
    if pictures.art_jpeg.is_some() {
        format!(
            "<image x=\"{inner_x}\" y=\"{inner_y}\" width=\"{inner_w}\" height=\"{inner_h}\" preserveAspectRatio=\"xMidYMid slice\" xlink:href=\"card-art\" clip-path=\"url(#art-clip)\"/><rect x=\"{stroke_x}\" y=\"{stroke_y}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#0c0a0a\" stroke-width=\"3\"/>",
            full::constants::ART_WIDTH - border,
            full::constants::ART_HEIGHT - border,
        )
    } else {
        let colors = full::FrameColors::for_frame(face.frame);
        format!(
            "<rect x=\"{inner_x}\" y=\"{inner_y}\" width=\"{inner_w}\" height=\"{inner_h}\" fill=\"{}\"/><rect x=\"{stroke_x}\" y=\"{stroke_y}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#0c0a0a\" stroke-width=\"3\"/>",
            colors.field,
            full::constants::ART_WIDTH - border,
            full::constants::ART_HEIGHT - border,
        )
    }
}

// no test_usage necessary
