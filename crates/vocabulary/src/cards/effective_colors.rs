use bevy::prelude::Component;
use derive_more::Deref;

use crate::cards;

#[derive(Component, Debug, Clone, PartialEq, Eq, Deref)]
pub struct EffectiveColors(Vec<cards::Color>);

impl From<Vec<cards::Color>> for EffectiveColors {
    fn from(mut colors: Vec<cards::Color>) -> Self {
        colors.sort_by_key(|color| match color {
            cards::Color::White => 0,
            cards::Color::Blue => 1,
            cards::Color::Black => 2,
            cards::Color::Red => 3,
            cards::Color::Green => 4,
        });
        colors.dedup();
        Self(colors)
    }
}

#[cfg(test)]
mod tests {
    use crate::cards;

    use super::EffectiveColors;

    #[test]
    fn test_usage() {
        let unordered = vec![
            cards::Color::Green,
            cards::Color::White,
            cards::Color::White,
        ];
        let ordered = EffectiveColors::from(unordered);
        assert_eq!(
            ordered.to_vec(),
            vec![cards::Color::White, cards::Color::Green]
        );
        assert_eq!(EffectiveColors::from(Vec::new()).to_vec(), Vec::new());
    }
}
