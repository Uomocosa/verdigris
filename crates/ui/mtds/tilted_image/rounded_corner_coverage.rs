pub fn rounded_corner_coverage(x: f32, y: f32, width: f32, height: f32, radius: f32) -> f32 {
    let half_width = width * 0.5;
    let half_height = height * 0.5;
    let in_horizontal_band = x < radius || x > width - radius;
    let in_vertical_band = y < radius || y > height - radius;
    if !in_horizontal_band || !in_vertical_band {
        return 1.0;
    }
    let offset_x = (x - half_width).abs() - (half_width - radius);
    let offset_y = (y - half_height).abs() - (half_height - radius);
    let outside = offset_x.max(0.0).hypot(offset_y.max(0.0));
    let distance = outside + offset_x.max(offset_y).min(0.0);
    (0.5 - distance).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::rounded_corner_coverage;

    #[test]
    fn test_usage() {
        let coverage = rounded_corner_coverage(0.8, 0.8, 10.0, 10.0, 1.0);
        assert!(coverage > 0.0 && coverage < 1.0);
    }

    #[test]
    fn center_is_opaque_and_outer_corner_is_transparent() {
        assert_eq!(rounded_corner_coverage(5.0, 5.0, 10.0, 10.0, 1.0), 1.0);
        assert_eq!(rounded_corner_coverage(0.0, 0.0, 10.0, 10.0, 1.0), 0.0);
        assert_eq!(rounded_corner_coverage(10.0, 10.0, 10.0, 10.0, 1.0), 0.0);
    }
}
