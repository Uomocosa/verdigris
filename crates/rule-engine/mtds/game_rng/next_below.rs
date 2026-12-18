use crate::rules;

pub fn next_below(rng: &mut rules::GameRng, n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    let Ok(modulus) = u64::try_from(n) else {
        return 0;
    };
    let Some(remainder) = rng.next_u64().checked_rem(modulus) else {
        return 0;
    };
    usize::try_from(remainder).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use crate::rules;

    #[test]
    fn test_usage() {
        let mut rng = rules::GameRng::seeded(7);
        assert!(rng.next_below(10) < 10);
        assert_eq!(rules::GameRng::seeded(7).next_below(1), 0);
        assert_eq!(rules::GameRng::seeded(7).next_below(0), 0);
    }
}
