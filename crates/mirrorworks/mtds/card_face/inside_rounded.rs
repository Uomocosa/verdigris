pub fn inside_rounded(
    dx: i64,
    dy: i64,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    rx: f32,
    ry: f32,
) -> bool {
    let to_f32 = |value: i64| f32::from(u16::try_from(value).unwrap_or(u16::MAX));
    let (cx, cy) = (to_f32(dx) + 0.5, to_f32(dy) + 0.5);
    let corner = |centre_x: f32, centre_y: f32| {
        let across = (cx - centre_x) / rx;
        let down = (cy - centre_y) / ry;
        across.mul_add(across, down.powi(2)) <= 1.0
    };
    if cx < left + rx && cy < top + ry {
        corner(left + rx, top + ry)
    } else if cx > right - rx && cy < top + ry {
        corner(right - rx, top + ry)
    } else if cx < left + rx && cy > bottom - ry {
        corner(left + rx, bottom - ry)
    } else if cx > right - rx && cy > bottom - ry {
        corner(right - rx, bottom - ry)
    } else {
        true
    }
}

// no test_usage necessary
