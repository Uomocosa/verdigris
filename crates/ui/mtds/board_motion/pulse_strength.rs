use crate::{PULSE_MIN_STRENGTH, PULSE_MS};

#[must_use]
pub fn pulse_strength(elapsed_ms: u32) -> f32 {
    let within_ms = u16::try_from(elapsed_ms % PULSE_MS).unwrap_or(u16::MAX);
    let within = f32::from(within_ms) / f32::from(u16::try_from(PULSE_MS).unwrap_or(u16::MAX));
    let cosine = (within * std::f32::consts::TAU).cos();
    let middle = f32::midpoint(1.0, PULSE_MIN_STRENGTH);
    let half_range = (1.0 - PULSE_MIN_STRENGTH) * 0.5;
    half_range.mul_add(-cosine, middle)
}

#[cfg(test)]
mod tests {
    use crate::BoardMotion;
    use crate::{PULSE_MIN_STRENGTH, PULSE_MS};

    #[test]
    fn test_usage() {
        assert!((BoardMotion::pulse_strength(0) - PULSE_MIN_STRENGTH).abs() < 0.001);
        assert!((BoardMotion::pulse_strength(PULSE_MS / 2) - 1.0).abs() < 0.001);
        assert!((BoardMotion::pulse_strength(PULSE_MS) - PULSE_MIN_STRENGTH).abs() < 0.001);
        for step in 0..16 {
            let value = BoardMotion::pulse_strength(step * PULSE_MS / 16);
            assert!((PULSE_MIN_STRENGTH..=1.0).contains(&value), "{value}");
        }
    }
}
