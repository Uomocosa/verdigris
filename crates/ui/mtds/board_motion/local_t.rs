#[must_use]
pub fn local_t(elapsed_ms: u32, delay_ms: u32, duration_ms: u32) -> f32 {
    if duration_ms == 0 {
        return f32::from(elapsed_ms >= delay_ms);
    }
    let past_delay = elapsed_ms.saturating_sub(delay_ms);
    let past = f32::from(u16::try_from(past_delay).unwrap_or(u16::MAX));
    let span = f32::from(u16::try_from(duration_ms).unwrap_or(u16::MAX));
    (past / span).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use crate::BoardMotion;

    #[test]
    fn test_usage() {
        assert_eq!(BoardMotion::local_t(0, 40, 240), 0.0);
        assert_eq!(BoardMotion::local_t(40, 40, 240), 0.0);
        assert!((BoardMotion::local_t(160, 40, 240) - 0.5).abs() < 0.001);
        assert_eq!(BoardMotion::local_t(280, 40, 240), 1.0);
        assert_eq!(BoardMotion::local_t(999, 40, 240), 1.0);
        assert_eq!(BoardMotion::local_t(0, 0, 0), 1.0);
    }
}
