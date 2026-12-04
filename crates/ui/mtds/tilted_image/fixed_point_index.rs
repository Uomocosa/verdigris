pub fn fixed_point_index(value: f32) -> u32 {
    if !value.is_finite() || value < 1.0 {
        return 0;
    }
    let bits = value.to_bits();
    let significand = (bits & 0x7F_FFFF) | 0x80_0000;
    let shift = ((bits >> 23) & 0xFF).saturating_sub(127);
    if shift < 23 {
        significand >> (23_u32.saturating_sub(shift))
    } else {
        significand << shift.saturating_sub(23)
    }
}

#[cfg(test)]
mod tests {
    use super::fixed_point_index;

    #[test]
    fn test_usage() {
        assert_eq!(fixed_point_index(2.9), 2);
        assert_eq!(fixed_point_index(0.0), 0);
    }

    #[test]
    fn truncates_without_rounding() {
        assert_eq!(fixed_point_index(511.99), 511);
        assert_eq!(fixed_point_index(f32::NAN), 0);
    }
}
