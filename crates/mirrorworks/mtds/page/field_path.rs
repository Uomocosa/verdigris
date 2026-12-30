use crate::full;

pub fn field_path() -> String {
    let left = full::constants::FIELD_X;
    let top = full::constants::FIELD_Y;
    let right = left + full::constants::FIELD_WIDTH;
    let bottom = top + full::constants::FIELD_HEIGHT;
    let small = full::constants::FIELD_RADIUS_TOP;
    let wide = full::constants::FIELD_RADIUS_BOTTOM_X;
    let tall = full::constants::FIELD_RADIUS_BOTTOM_Y;
    format!(
        "M{} {}H{}A{small} {small} 0 0 1 {right} {}V{}A{wide} {tall} 0 0 1 {} {bottom}H{}A{wide} {tall} 0 0 1 {left} {}V{}A{small} {small} 0 0 1 {} {top}Z",
        left + small,
        top,
        right - small,
        top + small,
        bottom - tall,
        right - wide,
        left + wide,
        bottom - tall,
        top + small,
        left + small,
    )
}

// no test_usage necessary
