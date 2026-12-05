use std::path::PathBuf;

use atomic_delegate_macros::atomic_delegates;
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, img, px, rgb};
use verdigris_rule_engine::cards::ManaSymbol;

use crate::cards;

pub struct TextBox {
    pub width: f32,
    pub lines: Vec<String>,
}

#[atomic_delegates]
impl TextBox {
    #[must_use]
    pub fn mana_symbol(token: &str) -> Option<ManaSymbol> {}

    #[must_use]
    pub fn symbol(token: &str) -> cards::PrintedSymbol {}

    #[must_use]
    pub fn line_elements(&self, line: &str) -> Vec<AnyElement> {}

    #[must_use]
    pub fn element(&self) -> AnyElement {}
}

impl TextBox {
    #[must_use]
    pub fn symbol_element(symbol: cards::PrintedSymbol, diameter: f32) -> AnyElement {
        match symbol {
            cards::PrintedSymbol::Mana(symbol) => {
                cards::ManaSymbolIcon { symbol, diameter }.element()
            }
            cards::PrintedSymbol::Tap => {
                img(PathBuf::from(format!("{}T.svg", cards::SYMBOL_ASSET_DIR)))
                    .w(px(diameter))
                    .h(px(diameter))
                    .into_any_element()
            }
            cards::PrintedSymbol::Unparsed(text) => div()
                .text_size(px(diameter * 1.1))
                .text_color(rgb(cards::INK))
                .child(text)
                .into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::cards::ManaSymbol;

    use crate::cards::{self, PrintedSymbol};

    use super::TextBox;

    #[test]
    fn test_usage() {
        let box_view = TextBox {
            width: cards::CARD_REFERENCE_WIDTH,
            lines: vec!["({T}: Add {G}.)".to_owned()],
        };
        assert_eq!(TextBox::mana_symbol("G"), Some(ManaSymbol::Green));
        assert!(matches!(TextBox::symbol("T"), PrintedSymbol::Tap));
        assert!(matches!(
            TextBox::symbol("nope"),
            PrintedSymbol::Unparsed(_)
        ));
        assert_eq!(box_view.line_elements(&box_view.lines[0]).len(), 5);
    }
}
