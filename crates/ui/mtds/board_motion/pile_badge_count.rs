#[must_use]
pub const fn pile_badge_count(before: usize, after: usize, landed: bool) -> usize {
    let shown = if landed { after } else { before };
    if shown >= 3 { shown } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::pile_badge_count;

    #[test]
    fn test_usage() {
        assert_eq!(pile_badge_count(3, 4, false), 3);
        assert_eq!(pile_badge_count(3, 4, true), 4);
        assert_eq!(pile_badge_count(2, 3, false), 0);
        assert_eq!(pile_badge_count(2, 3, true), 3);
        assert_eq!(pile_badge_count(4, 5, true), 5);
        assert_eq!(pile_badge_count(0, 1, true), 0);
    }
}
