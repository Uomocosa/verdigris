pub fn whole_number(value: f32) -> u32 {
    let rounded = value.round();
    if !rounded.is_finite() || rounded < 1.0 {
        return 0;
    }
    if rounded >= 4_294_967_296.0 {
        return u32::MAX;
    }
    let bits = rounded.to_bits();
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
    use super::whole_number;

    #[test]
    fn test_usage() {
        assert_eq!(whole_number(12.6), 13);
        assert_eq!(whole_number(3.0), 3);
    }

    #[test]
    fn saturates_negative_nan_and_oversized_values() {
        assert_eq!(whole_number(-1.0), 0);
        assert_eq!(whole_number(f32::NAN), 0);
        assert_eq!(whole_number(4_294_967_296.0), u32::MAX);
    }
}
