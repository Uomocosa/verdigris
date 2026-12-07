use atomic_delegate_macros::atomic_delegates;
use gpui::AnyElement;
use verdigris_rule_engine::cards::ManaSymbol;

pub struct CostPlate {
    pub width: f32,
    pub mana_symbols: Vec<ManaSymbol>,
}

#[atomic_delegates]
impl CostPlate {
    #[must_use]
    pub fn element(&self) -> AnyElement {}
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::cards::ManaSymbol;

    use crate::cards;

    use super::CostPlate;

    #[test]
    fn test_usage() {
        let plate = CostPlate {
            width: cards::CARD_REFERENCE_WIDTH,
            mana_symbols: vec![ManaSymbol::Generic(1), ManaSymbol::Green],
        };
        assert_eq!(plate.width, cards::CARD_REFERENCE_WIDTH);
        assert_eq!(plate.mana_symbols.len(), 2);
    }
}
