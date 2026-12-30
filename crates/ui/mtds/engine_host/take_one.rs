pub fn take_one(counts: &mut [u32; 6], first: usize, second: usize) -> bool {
    for index in [first, second] {
        if let Some(count) = counts.get_mut(index)
            && *count > 0
        {
            *count = count.saturating_sub(1);
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::take_one;

    #[test]
    fn test_usage() {
        let mut counts = [0, 1, 0, 0, 0, 0];
        assert!(take_one(&mut counts, 0, 1));
        assert_eq!(counts, [0; 6]);
        assert!(!take_one(&mut counts, 0, usize::MAX));
    }
}
