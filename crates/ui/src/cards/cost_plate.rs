use crate::ManaCostSymbol;
use atomic_delegate_macros::atomic_delegates;
use gpui::{AnyElement, SvgRenderer};

pub struct CostPlate {
    pub width: f32,
    pub mana_symbols: Vec<ManaCostSymbol>,
}

#[atomic_delegates]
impl CostPlate {
    #[must_use]
    pub fn element(&self, renderer: &SvgRenderer, scale_factor: f32) -> AnyElement {}
}

#[cfg(test)]
mod tests {
    use crate::ManaCostSymbol;

    use super::CostPlate;

    #[test]
    fn test_usage() {
        let plate = CostPlate {
            width: 190.0,
            mana_symbols: vec![ManaCostSymbol::Generic(1), ManaCostSymbol::Green],
        };
        assert_eq!(plate.width, 190.0);
        assert_eq!(plate.mana_symbols.len(), 2);
    }
}
