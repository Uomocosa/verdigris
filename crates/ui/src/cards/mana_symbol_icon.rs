use std::path::PathBuf;
use std::sync::Arc;

use atomic_delegate_macros::atomic_delegates;
use gpui::{AnyElement, RenderImage, SvgRenderer};
use verdigris_rule_engine::cards::Color;

use crate::ManaCostSymbol;

use crate::cards;

pub struct ManaSymbolIcon {
    pub symbol: ManaCostSymbol,
    pub diameter: f32,
}

#[atomic_delegates]
impl ManaSymbolIcon {
    #[must_use]
    pub fn element(&self, renderer: &SvgRenderer, scale_factor: f32) -> AnyElement {}

    #[must_use]
    pub fn svg_path(symbol: ManaCostSymbol) -> Option<PathBuf> {}

    #[must_use]
    pub fn svg_with_shadow(image: &Arc<RenderImage>, diameter: f32) -> AnyElement {}

    #[must_use]
    pub fn image(&self, renderer: &SvgRenderer, scale_factor: f32) -> Option<Arc<RenderImage>> {}
}

impl ManaSymbolIcon {
    #[must_use]
    pub const fn color_fill(color: Color) -> u32 {
        match color {
            Color::White => cards::MANA_WHITE,
            Color::Blue => cards::MANA_BLUE,
            Color::Black => cards::MANA_BLACK,
            Color::Red => cards::MANA_RED,
            Color::Green => cards::MANA_GREEN,
        }
    }

    #[must_use]
    pub const fn color_code(color: Color) -> &'static str {
        match color {
            Color::White => "W",
            Color::Blue => "U",
            Color::Black => "B",
            Color::Red => "R",
            Color::Green => "G",
        }
    }

    #[must_use]
    pub const fn circle_fill(symbol: &ManaCostSymbol) -> u32 {
        match symbol {
            ManaCostSymbol::White => Self::color_fill(Color::White),
            ManaCostSymbol::Blue => Self::color_fill(Color::Blue),
            ManaCostSymbol::Black => Self::color_fill(Color::Black),
            ManaCostSymbol::Red => Self::color_fill(Color::Red),
            ManaCostSymbol::Green => Self::color_fill(Color::Green),
            ManaCostSymbol::Colorless
            | ManaCostSymbol::Generic(_)
            | ManaCostSymbol::Variable(_)
            | ManaCostSymbol::Snow
            | ManaCostSymbol::Half(None)
            | ManaCostSymbol::Infinity => cards::MANA_GENERIC,
            ManaCostSymbol::Hybrid(first, _)
            | ManaCostSymbol::TwoHybrid(first)
            | ManaCostSymbol::ColorlessHybrid(first)
            | ManaCostSymbol::Phyrexian(first)
            | ManaCostSymbol::PhyrexianHybrid(first, _)
            | ManaCostSymbol::Half(Some(first)) => Self::color_fill(*first),
        }
    }

    #[must_use]
    pub fn label(symbol: &ManaCostSymbol) -> String {
        match symbol {
            ManaCostSymbol::White => Self::color_code(Color::White).to_owned(),
            ManaCostSymbol::Blue => Self::color_code(Color::Blue).to_owned(),
            ManaCostSymbol::Black => Self::color_code(Color::Black).to_owned(),
            ManaCostSymbol::Red => Self::color_code(Color::Red).to_owned(),
            ManaCostSymbol::Green => Self::color_code(Color::Green).to_owned(),
            ManaCostSymbol::Colorless => "C".to_owned(),
            ManaCostSymbol::Generic(amount) => amount.to_string(),
            ManaCostSymbol::Variable(_) => "X".to_owned(),
            ManaCostSymbol::Snow => "❄".to_owned(),
            ManaCostSymbol::Hybrid(first, second) => {
                format!("{}/{}", Self::color_code(*first), Self::color_code(*second))
            }
            ManaCostSymbol::TwoHybrid(color) => format!("2/{}", Self::color_code(*color)),
            ManaCostSymbol::ColorlessHybrid(color) => format!("C/{}", Self::color_code(*color)),
            ManaCostSymbol::Phyrexian(_) | ManaCostSymbol::PhyrexianHybrid(_, _) => "Φ".to_owned(),
            ManaCostSymbol::Half(_) => "½".to_owned(),
            ManaCostSymbol::Infinity => "∞".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::cards::Color;

    use crate::ManaCostSymbol;

    use crate::cards;

    use super::ManaSymbolIcon;

    #[test]
    fn test_usage() {
        assert_eq!(ManaSymbolIcon::color_fill(Color::Blue), cards::MANA_BLUE);
        assert_eq!(
            ManaSymbolIcon::circle_fill(&ManaCostSymbol::Red),
            cards::MANA_RED
        );
        assert_eq!(ManaSymbolIcon::label(&ManaCostSymbol::White), "W");
        assert_eq!(ManaSymbolIcon::label(&ManaCostSymbol::Generic(3)), "3");
        assert!(ManaSymbolIcon::svg_path(ManaCostSymbol::White).is_some());
        let icon = ManaSymbolIcon {
            symbol: ManaCostSymbol::Phyrexian(Color::Green),
            diameter: 16.0,
        };
        assert_eq!(ManaSymbolIcon::label(&icon.symbol), "Φ");
        assert_eq!(icon.diameter, 16.0);
    }
}
