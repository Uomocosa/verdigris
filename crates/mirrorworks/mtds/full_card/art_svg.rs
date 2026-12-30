use crate::full::FrameColors;
use crate::full::constants;
use crate::{CardFace, Pictures};

pub fn art_svg(face: &CardFace, pictures: &Pictures) -> String {
    let inner = if pictures.art_jpeg.is_some() {
        format!(
            "<image x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"xMidYMid slice\" xlink:href=\"card-art\" clip-path=\"url(#art-clip)\"/>",
            constants::ART_X,
            constants::ART_Y,
            constants::ART_WIDTH,
            constants::ART_HEIGHT
        )
    } else {
        format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\" opacity=\"0.55\"/>",
            constants::ART_X,
            constants::ART_Y,
            constants::ART_WIDTH,
            constants::ART_HEIGHT,
            FrameColors::for_frame(face.frame).line
        )
    };
    format!(
        "{inner}<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#0c0a0a\" stroke-width=\"3\"/>",
        constants::ART_X,
        constants::ART_Y,
        constants::ART_WIDTH,
        constants::ART_HEIGHT
    )
}
