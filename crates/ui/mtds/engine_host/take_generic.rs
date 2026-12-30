pub fn take_generic(counts: &mut [u32; 6], amount: u32) -> bool {
    if counts.iter().sum::<u32>() < amount {
        return false;
    }
    let mut left = amount;
    for count in counts.iter_mut() {
        let taken = (*count).min(left);
        *count = count.saturating_sub(taken);
        left = left.saturating_sub(taken);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::take_generic;

    #[test]
    fn test_usage() {
        let mut counts = [1, 0, 2, 0, 0, 0];
        assert!(take_generic(&mut counts, 3));
        assert_eq!(counts, [0; 6]);
        assert!(!take_generic(&mut counts, 1));
    }
}
