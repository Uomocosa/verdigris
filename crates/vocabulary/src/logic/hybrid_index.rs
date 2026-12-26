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

/// 107.4e: the color pair in the `hybrid_index` slot `index`.
///
/// Pairs are in color order (105.1: white, blue, black, red, green);
/// `None` outside the ten slots. The reverse lookup reads `hybrid_index`,
/// so the pair order is written once.
#[must_use]
pub fn hybrid_pair(index: usize) -> Option<(terms::Color, terms::Color)> {
    const COLORS: [terms::Color; 5] = [
        terms::Color::White,
        terms::Color::Blue,
        terms::Color::Black,
        terms::Color::Red,
        terms::Color::Green,
    ];
    let mut low = 0;
    while low < COLORS.len() {
        let Some(first) = COLORS.get(low) else {
            break;
        };
        let mut high = low.saturating_add(1);
        while high < COLORS.len() {
            let Some(second) = COLORS.get(high) else {
                break;
            };
            let pair = (*first, *second);
            let (low_color, high_color) = pair;
            if hybrid_index(low_color, high_color) == index {
                return Some(pair);
            }
            high = high.saturating_add(1);
        }
        low = low.saturating_add(1);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{hybrid_index, hybrid_pair};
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
        assert_eq!(hybrid_pair(0), Some((Color::White, Color::Blue)));
        assert_eq!(hybrid_pair(3), Some((Color::White, Color::Green)));
        assert_eq!(hybrid_pair(9), Some((Color::Red, Color::Green)));
        assert_eq!(hybrid_pair(10), None);
    }
}
