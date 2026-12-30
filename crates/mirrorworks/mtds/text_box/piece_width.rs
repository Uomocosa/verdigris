use crate::CardFace;

pub fn piece_width(piece: &str, is_symbol: bool, size: f32, options: &usvg::Options) -> f32 {
    if is_symbol {
        return size * 0.95;
    }
    CardFace::measure_text(piece, size, 450, "STIX Two Text", options).map_or_else(
        || f32::from(u16::try_from(piece.chars().count()).unwrap_or(u16::MAX)) * size * 0.5,
        |(width, _height)| width,
    )
}

// no test_usage necessary
