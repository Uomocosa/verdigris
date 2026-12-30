pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        2.0 * t * t
    } else {
        let x = (-2.0f32).mul_add(t, 2.0);
        1.0 - x * x / 2.0
    }
}

#[cfg(test)]
mod tests {
    use crate::BoardMotion;

    #[test]
    fn test_usage() {
        assert_eq!(BoardMotion::ease_in_out(0.0), 0.0);
        assert_eq!(BoardMotion::ease_in_out(0.5), 0.5);
        assert_eq!(BoardMotion::ease_in_out(1.0), 1.0);
        assert!((BoardMotion::ease_in_out(0.25) - 0.125).abs() < 0.001);
        assert!((BoardMotion::ease_in_out(0.75) - 0.875).abs() < 0.001);
    }
}
