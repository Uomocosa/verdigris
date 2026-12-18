use crate::rules;

pub fn next_u64(rng: &mut rules::GameRng) -> u64 {
    **rng = (**rng).wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = **rng;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use crate::rules;

    #[test]
    fn test_usage() {
        let mut first = rules::GameRng::seeded(7);
        let mut second = rules::GameRng::seeded(7);
        assert_eq!(first.next_u64(), second.next_u64());
    }
}
