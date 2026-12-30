pub fn board_scale(width: f32, height: f32) -> f32 {
    let unclamped = if width >= height {
        (width / 1280.0).min(height / 800.0)
    } else {
        (width / 800.0).min(height / 1280.0)
    };
    unclamped.clamp(0.0, 2.0)
}

#[cfg(test)]
mod tests {
    use super::board_scale;

    #[test]
    fn test_usage() {
        let landscape = board_scale(1280.0, 800.0);
        let portrait = board_scale(800.0, 1280.0);
        let wide = board_scale(2560.0, 1080.0);
        let capped = board_scale(3840.0, 2400.0);
        assert!((landscape - 1.0).abs() < 0.001);
        assert!((portrait - 1.0).abs() < 0.001);
        assert!((wide - 1.35).abs() < 0.001);
        assert!((capped - 2.0).abs() < 0.001);
    }
}
