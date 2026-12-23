use crate::terms;

/// 107.4f: the `Cost::phyrexian` slot of a color (white, blue, black, red, green).
#[must_use]
pub const fn phyrexian_index(color: terms::Color) -> usize {
    match color {
        terms::Color::White => 0,
        terms::Color::Blue => 1,
        terms::Color::Black => 2,
        terms::Color::Red => 3,
        terms::Color::Green => 4,
    }
}

#[cfg(test)]
mod tests {
    use super::phyrexian_index;
    use crate::terms;

    #[test]
    fn test_usage() {
        assert_eq!(phyrexian_index(terms::Color::White), 0);
        assert_eq!(phyrexian_index(terms::Color::Blue), 1);
        assert_eq!(phyrexian_index(terms::Color::Black), 2);
        assert_eq!(phyrexian_index(terms::Color::Red), 3);
        assert_eq!(phyrexian_index(terms::Color::Green), 4);
    }
}
