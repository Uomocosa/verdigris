use verdigris_rule_engine::cards;

use crate::EngineHost;

pub fn can_afford(cost: &[cards::ManaSymbol], available: [u32; 6]) -> bool {
    let mut counts = available;
    let mut generic = 0_u32;
    for symbol in cost {
        match *symbol {
            cards::ManaSymbol::Generic(amount) => {
                generic = generic.saturating_add(amount);
            }
            cards::ManaSymbol::Variable(_) | cards::ManaSymbol::Infinity => {}
            cards::ManaSymbol::Snow | cards::ManaSymbol::Half(None) => {
                generic = generic.saturating_add(1);
            }
            cards::ManaSymbol::TwoHybrid(color) => {
                if !EngineHost::take_one(&mut counts, EngineHost::mana_index(color), usize::MAX) {
                    generic = generic.saturating_add(2);
                }
            }
            cards::ManaSymbol::Half(Some(color)) => {
                if !EngineHost::take_one(&mut counts, EngineHost::mana_index(color), usize::MAX) {
                    generic = generic.saturating_add(1);
                }
            }
            single => {
                let (first, second) = EngineHost::symbol_colors(single);
                if !EngineHost::take_one(&mut counts, first, second) {
                    return false;
                }
            }
        }
    }
    EngineHost::take_generic(&mut counts, generic)
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::cards::ManaSymbol;

    use super::can_afford;

    #[test]
    fn test_usage() {
        assert!(can_afford(&[ManaSymbol::Green], [0, 0, 0, 0, 1, 0]));
        assert!(!can_afford(
            &[ManaSymbol::Black, ManaSymbol::Black],
            [0, 0, 1, 0, 6, 0]
        ));
        assert!(can_afford(&[ManaSymbol::Generic(2)], [0, 0, 0, 0, 0, 2]));
        assert!(!can_afford(&[ManaSymbol::Colorless], [0, 0, 0, 0, 6, 0]));
    }
}
