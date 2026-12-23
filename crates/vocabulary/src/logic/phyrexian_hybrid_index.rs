use crate::logic;
use crate::terms;

/// 107.4f: the `Cost::phyrexian_hybrid` slot of an unordered color pair, pairs in
/// color order: {W/U/P}=0, {W/B/P}=1, {W/R/P}=2, {W/G/P}=3, {U/B/P}=4, {U/R/P}=5,
/// {U/G/P}=6, {B/R/P}=7, {B/G/P}=8, {R/G/P}=9.
#[must_use]
pub const fn phyrexian_hybrid_index(first: terms::Color, second: terms::Color) -> usize {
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
    use super::phyrexian_hybrid_index;
    use crate::terms;

    #[test]
    fn test_usage() {
        use terms::Color;
        assert_eq!(phyrexian_hybrid_index(Color::White, Color::Blue), 0);
        assert_eq!(phyrexian_hybrid_index(Color::Blue, Color::White), 0);
        assert_eq!(phyrexian_hybrid_index(Color::White, Color::Green), 3);
        assert_eq!(phyrexian_hybrid_index(Color::Blue, Color::Green), 6);
        assert_eq!(phyrexian_hybrid_index(Color::Green, Color::Blue), 6);
        assert_eq!(phyrexian_hybrid_index(Color::Red, Color::Green), 9);
    }
}
