use atomic_delegate_macros::atomic_delegates;
use gpui::{AnyElement, SvgRenderer};
use verdigris_rule_engine::cards::ManaSymbol;

pub struct CostPlate {
    pub width: f32,
    pub mana_symbols: Vec<ManaSymbol>,
}

#[atomic_delegates]
impl CostPlate {
    #[must_use]
    pub fn element(&self, renderer: &SvgRenderer, scale_factor: f32) -> AnyElement {}
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::cards::ManaSymbol;

    use super::CostPlate;

    #[test]
    fn test_usage() {
        let plate = CostPlate {
            width: 190.0,
            mana_symbols: vec![ManaSymbol::Generic(1), ManaSymbol::Green],
        };
        assert_eq!(plate.width, 190.0);
        assert_eq!(plate.mana_symbols.len(), 2);
    }
}
