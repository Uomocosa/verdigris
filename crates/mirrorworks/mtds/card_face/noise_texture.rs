use crate::CardFace;
use crate::constants;

pub fn noise_texture(
    _width: f32,
    _height: f32,
    frequency_x: f32,
    frequency_y: f32,
    seed: u32,
    _opacity: f32,
) -> String {
    let size = constants::NOISE_TILE_SIZE;
    let href = format!(
        "card-noise:{seed}:{}:{}",
        frequency_x.to_bits(),
        frequency_y.to_bits()
    );
    if CardFace::noise_tile(&href).is_none() {
        return String::new();
    }
    format!(
        "<pattern id=\"card-noise\" width=\"{size}\" height=\"{size}\" \
         patternUnits=\"userSpaceOnUse\"><image width=\"{size}\" height=\"{size}\" \
         href=\"{href}\"/></pattern>"
    )
}

// no test_usage necessary
