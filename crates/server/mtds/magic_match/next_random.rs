pub const fn next_random(state: &mut u64) -> u64 {
    let mut value = *state;
    if value == 0 {
        value = 0x9E37_79B9_7F4A_7C15;
    }
    value ^= value << 13;
    value ^= value >> 7;
    value ^= value << 17;
    *state = value;
    value
}

#[cfg(test)]
mod tests {
    use super::next_random;

    #[test]
    fn test_usage() {
        let mut state = 7_u64;
        let first = next_random(&mut state);
        let second = next_random(&mut state);
        assert_ne!(first, 0);
        assert_ne!(first, second);
        let mut seeded = 7_u64;
        assert_eq!(
            next_random(&mut seeded),
            first,
            "the same seed deals the same game"
        );
    }
}
