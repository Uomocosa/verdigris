use std::path::PathBuf;
use std::sync::Arc;

use atomic_delegate_macros::atomic_delegates;
use gpui::{AnyElement, RenderImage, SvgRenderer};
use verdigris_rule_engine::cards::{Color, ManaSymbol};

use crate::cards;

pub struct ManaSymbolIcon {
    pub symbol: ManaSymbol,
    pub diameter: f32,
}

#[atomic_delegates]
impl ManaSymbolIcon {
    #[must_use]
    pub fn element(&self, renderer: &SvgRenderer, scale_factor: f32) -> AnyElement {}

    #[must_use]
    pub fn svg_path(symbol: ManaSymbol) -> Option<PathBuf> {}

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
    pub const fn circle_fill(symbol: ManaSymbol) -> u32 {
        match symbol {
            ManaSymbol::White => Self::color_fill(Color::White),
            ManaSymbol::Blue => Self::color_fill(Color::Blue),
            ManaSymbol::Black => Self::color_fill(Color::Black),
            ManaSymbol::Red => Self::color_fill(Color::Red),
            ManaSymbol::Green => Self::color_fill(Color::Green),
            ManaSymbol::Colorless
            | ManaSymbol::Generic(_)
            | ManaSymbol::Variable(_)
            | ManaSymbol::Snow
            | ManaSymbol::Half(None)
            | ManaSymbol::Infinity => cards::MANA_GENERIC,
            ManaSymbol::Hybrid(first, _)
            | ManaSymbol::TwoHybrid(first)
            | ManaSymbol::ColorlessHybrid(first)
            | ManaSymbol::Phyrexian(first)
            | ManaSymbol::PhyrexianHybrid(first, _)
            | ManaSymbol::Half(Some(first)) => Self::color_fill(first),
        }
    }

    #[must_use]
    pub fn label(symbol: ManaSymbol) -> String {
        match symbol {
            ManaSymbol::White => Self::color_code(Color::White).to_owned(),
            ManaSymbol::Blue => Self::color_code(Color::Blue).to_owned(),
            ManaSymbol::Black => Self::color_code(Color::Black).to_owned(),
            ManaSymbol::Red => Self::color_code(Color::Red).to_owned(),
            ManaSymbol::Green => Self::color_code(Color::Green).to_owned(),
            ManaSymbol::Colorless => "C".to_owned(),
            ManaSymbol::Generic(amount) => amount.to_string(),
            ManaSymbol::Variable(_) => "X".to_owned(),
            ManaSymbol::Snow => "❄".to_owned(),
            ManaSymbol::Hybrid(first, second) => {
                format!("{}/{}", Self::color_code(first), Self::color_code(second))
            }
            ManaSymbol::TwoHybrid(color) => format!("2/{}", Self::color_code(color)),
            ManaSymbol::ColorlessHybrid(color) => format!("C/{}", Self::color_code(color)),
            ManaSymbol::Phyrexian(_) | ManaSymbol::PhyrexianHybrid(_, _) => "Φ".to_owned(),
            ManaSymbol::Half(_) => "½".to_owned(),
            ManaSymbol::Infinity => "∞".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::cards::{Color, ManaSymbol};

    use crate::cards;

    use super::ManaSymbolIcon;

    #[test]
    fn test_usage() {
        assert_eq!(ManaSymbolIcon::color_fill(Color::Blue), cards::MANA_BLUE);
        assert_eq!(
            ManaSymbolIcon::circle_fill(ManaSymbol::Red),
            cards::MANA_RED
        );
        assert_eq!(ManaSymbolIcon::label(ManaSymbol::White), "W");
        assert_eq!(ManaSymbolIcon::label(ManaSymbol::Generic(3)), "3");
        assert!(ManaSymbolIcon::svg_path(ManaSymbol::White).is_some());
        let icon = ManaSymbolIcon {
            symbol: ManaSymbol::Phyrexian(Color::Green),
            diameter: 16.0,
        };
        assert_eq!(ManaSymbolIcon::label(icon.symbol), "Φ");
        assert_eq!(icon.diameter, 16.0);
    }
}
