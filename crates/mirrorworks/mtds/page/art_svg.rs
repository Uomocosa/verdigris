use crate::full;
use crate::{CardFace, Pictures};

pub fn art_svg(face: &CardFace, pictures: &Pictures) -> String {
    let inner = if pictures.art_jpeg.is_some() {
        format!(
            "<image x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"xMidYMid slice\" xlink:href=\"card-art\" clip-path=\"url(#art-clip)\"/>",
            full::constants::ART_X,
            full::constants::ART_Y,
            full::constants::ART_WIDTH,
            full::constants::ART_HEIGHT
        )
    } else {
        format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\" opacity=\"0.55\"/>",
            full::constants::ART_X,
            full::constants::ART_Y,
            full::constants::ART_WIDTH,
            full::constants::ART_HEIGHT,
            full::FrameColors::for_frame(face.frame).line
        )
    };
    format!(
        "{inner}<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#0c0a0a\" stroke-width=\"3\"/>",
        full::constants::ART_X,
        full::constants::ART_Y,
        full::constants::ART_WIDTH,
        full::constants::ART_HEIGHT
    )
}

// no test_usage necessary
