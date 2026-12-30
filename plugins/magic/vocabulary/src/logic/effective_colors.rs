use crate::terms;
use bevy::prelude::Component;
use derive_more::Deref;

/// The colours an object currently has after continuous effects.
#[derive(Component, Debug, Clone, PartialEq, Eq, Deref)]
pub struct EffectiveColors(Vec<terms::Color>);

impl From<Vec<terms::Color>> for EffectiveColors {
    fn from(mut colors: Vec<terms::Color>) -> Self {
        colors.sort_by_key(|color| match color {
            terms::Color::White => 0,
            terms::Color::Blue => 1,
            terms::Color::Black => 2,
            terms::Color::Red => 3,
            terms::Color::Green => 4,
        });
        colors.dedup();
        Self(colors)
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::EffectiveColors;

    #[test]
    fn test_usage() {
        let unordered = vec![
            terms::Color::Green,
            terms::Color::White,
            terms::Color::White,
        ];
        let ordered = EffectiveColors::from(unordered);
        assert_eq!(
            ordered.to_vec(),
            vec![terms::Color::White, terms::Color::Green]
        );
        assert_eq!(EffectiveColors::from(Vec::new()).to_vec(), Vec::new());
    }
}
