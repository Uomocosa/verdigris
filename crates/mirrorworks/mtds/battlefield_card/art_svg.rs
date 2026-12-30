use crate::battlefield::FrameColors;
use crate::battlefield::constants;
use crate::{CardFace, Pictures};

pub fn art_svg(face: &CardFace, pictures: &Pictures) -> String {
    let band_x = constants::BORDER_SIDE;
    let band_y = constants::BORDER_TOP;
    let band_w = constants::CARD_WIDTH - constants::BORDER_SIDE - constants::BORDER_SIDE;
    let band_h = constants::CARD_HEIGHT - constants::BORDER_TOP - constants::BORDER_BOTTOM;
    let art_x = band_x + 5.0;
    let art_y = band_y + 19.0;
    let art_w = band_w - 10.0;
    let art_h = band_y + band_h - 4.0 - art_y;
    let inner = if pictures.art_jpeg.is_some() {
        format!(
            "<image x=\"{art_x}\" y=\"{art_y}\" width=\"{art_w}\" height=\"{art_h}\" preserveAspectRatio=\"xMidYMid slice\" xlink:href=\"card-art\" clip-path=\"url(#art-clip)\"/>"
        )
    } else {
        format!(
            "<rect x=\"{art_x}\" y=\"{art_y}\" width=\"{art_w}\" height=\"{art_h}\" rx=\"1.5\" fill=\"{}\" opacity=\"0.65\"/>",
            FrameColors::for_frame(face.frame).frame_bottom
        )
    };
    format!(
        "{inner}<rect x=\"{art_x}\" y=\"{art_y}\" width=\"{art_w}\" height=\"{art_h}\" rx=\"1.5\" fill=\"none\" stroke=\"#0d0b09\" stroke-width=\"1\"/>"
    )
}
