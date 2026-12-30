pub fn rounded_path(x: f32, y: f32, w: f32, h: f32, rx: f32, ry: f32) -> String {
    let right = x + w;
    let bottom = y + h;
    format!(
        "M{} {y}H{}A{rx} {ry} 0 0 1 {right} {}V{}A{rx} {ry} 0 0 1 {} {bottom}H{}A{rx} {ry} 0 0 1 {x} {}V{}A{rx} {ry} 0 0 1 {} {y}Z",
        x + rx,
        right - rx,
        y + ry,
        bottom - ry,
        right - rx,
        x + rx,
        bottom - ry,
        y + ry,
        x + rx,
    )
}

// no test_usage necessary
