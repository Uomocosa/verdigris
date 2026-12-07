use atomic_delegate_macros::atomic_delegates;
use gpui::AnyElement;
use verdigris_rule_engine::cards::ManaSymbol;

pub struct NameBar {
    pub width: f32,
    pub height: f32,
    pub text_size: f32,
    pub name: String,
    pub mana_symbols: Vec<ManaSymbol>,
    pub tint: u32,
}

#[atomic_delegates]
impl NameBar {
    #[must_use]
    pub fn element(self) -> AnyElement {}
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::cards::ManaSymbol;

    use crate::cards;

    use super::NameBar;

    #[test]
    fn test_usage() {
        let bar = NameBar {
            width: cards::CARD_REFERENCE_WIDTH,
            height: cards::CARD_REFERENCE_WIDTH * cards::NAME_BAR_HEIGHT_RATIO,
            text_size: cards::CARD_REFERENCE_WIDTH * cards::NAME_TEXT_RATIO,
            name: "Grizzly Bears".to_owned(),
            mana_symbols: vec![ManaSymbol::Generic(1), ManaSymbol::Green],
            tint: cards::GREEN_TINT,
        };
        assert_eq!(bar.name, "Grizzly Bears");
        assert_eq!(bar.mana_symbols.len(), 2);
        assert_eq!(bar.tint, cards::GREEN_TINT);
    }
}
