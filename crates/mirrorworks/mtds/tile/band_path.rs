use crate::battlefield;

pub fn band_path() -> String {
    let band_x = battlefield::constants::BORDER_SIDE;
    let band_y = battlefield::constants::BORDER_TOP;
    let band_w =
        battlefield::constants::BORDER_SIDE.mul_add(-2.0, battlefield::constants::CARD_WIDTH);
    let band_h = battlefield::constants::CARD_HEIGHT
        - battlefield::constants::BORDER_TOP
        - battlefield::constants::BORDER_BOTTOM;
    let band_right = band_x + band_w;
    let band_bottom = band_y + band_h;
    let top_corner = battlefield::constants::BAND_RADIUS_TOP;
    let bottom_corner = battlefield::constants::BAND_RADIUS_BOTTOM;
    format!(
        "M{} {band_y}H{}A{top_corner} {top_corner} 0 0 1 {band_right} {}V{}A{bottom_corner} {bottom_corner} 0 0 1 {} {band_bottom}H{}A{bottom_corner} {bottom_corner} 0 0 1 {band_x} {}V{}A{top_corner} {top_corner} 0 0 1 {} {band_y}Z",
        band_x + top_corner,
        band_right - top_corner,
        band_y + top_corner,
        band_bottom - bottom_corner,
        band_right - bottom_corner,
        band_x + bottom_corner,
        band_bottom - bottom_corner,
        band_y + top_corner,
        band_x + top_corner,
    )
}

// no test_usage necessary
