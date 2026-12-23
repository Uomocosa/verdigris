use crate::logic;
use crate::terms;

/// 107.4e: the `Cost::hybrid` slot of an unordered color pair, pairs in color
/// order: {W/U}=0, {W/B}=1, {W/R}=2, {W/G}=3, {U/B}=4, {U/R}=5, {U/G}=6,
/// {B/R}=7, {B/G}=8, {R/G}=9.
#[must_use]
pub const fn hybrid_index(first: terms::Color, second: terms::Color) -> usize {
    let (low, high) = if logic::phyrexian_index(first) <= logic::phyrexian_index(second) {
        (
            logic::phyrexian_index(first),
            logic::phyrexian_index(second),
        )
    } else {
        (
            logic::phyrexian_index(second),
            logic::phyrexian_index(first),
        )
    };
    low.saturating_mul(4)
        .saturating_sub(low.saturating_mul(low.saturating_sub(1)) / 2)
        .saturating_add(high)
        .saturating_sub(low)
        .saturating_sub(1)
}

#[cfg(test)]
mod tests {
    use super::hybrid_index;
    use crate::terms;

    #[test]
    fn test_usage() {
        use terms::Color;
        assert_eq!(hybrid_index(Color::White, Color::Blue), 0);
        assert_eq!(hybrid_index(Color::Blue, Color::White), 0);
        assert_eq!(hybrid_index(Color::White, Color::Green), 3);
        assert_eq!(hybrid_index(Color::Green, Color::White), 3);
        assert_eq!(hybrid_index(Color::Blue, Color::Green), 6);
        assert_eq!(hybrid_index(Color::Red, Color::Green), 9);
    }
}
