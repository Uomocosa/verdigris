pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    (1.0 - t).mul_add(-(1.0 - t), 1.0)
}

#[cfg(test)]
mod tests {
    use crate::BoardMotion;

    #[test]
    fn test_usage() {
        assert_eq!(BoardMotion::ease_out(0.0), 0.0);
        assert_eq!(BoardMotion::ease_out(1.0), 1.0);
        assert!((BoardMotion::ease_out(0.5) - 0.75).abs() < 0.001);
        assert_eq!(BoardMotion::ease_out(-1.0), 0.0);
        assert_eq!(BoardMotion::ease_out(2.0), 1.0);
    }
}
