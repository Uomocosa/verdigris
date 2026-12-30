use crate::CardFace;
use crate::constants;

const TILE_CYCLES: f32 = 8.0;

pub fn noise_texture(
    width: f32,
    height: f32,
    frequency_x: f32,
    frequency_y: f32,
    seed: u32,
    _opacity: f32,
) -> String {
    let tile_extent = |field: f32, frequency: f32| -> u32 {
        let minimum = f32::from(u16::try_from(constants::NOISE_TILE_SIZE).unwrap_or(u16::MAX));
        let field = if field.is_finite() && field > 0.0 {
            field.ceil()
        } else {
            minimum
        };
        let wanted = if frequency.is_finite() && frequency > 0.0 {
            (TILE_CYCLES / frequency).ceil()
        } else {
            minimum
        };
        let extent = wanted.clamp(minimum, field.max(minimum)).round();
        extent.to_string().parse::<u32>().unwrap_or(constants::NOISE_TILE_SIZE)
    };
    let tile_width = tile_extent(width, frequency_x);
    let tile_height = tile_extent(height, frequency_y);
    let href = format!(
        "card-noise:{seed}:{}:{}:{tile_width}:{tile_height}",
        frequency_x.to_bits(),
        frequency_y.to_bits()
    );
    if CardFace::noise_tile(&href).is_none() {
        return String::new();
    }
    format!(
        "<pattern id=\"card-noise\" width=\"{tile_width}\" height=\"{tile_height}\" \
         patternUnits=\"userSpaceOnUse\"><image width=\"{tile_width}\" height=\"{tile_height}\" \
         href=\"{href}\"/></pattern>"
    )
}

// no test_usage necessary
