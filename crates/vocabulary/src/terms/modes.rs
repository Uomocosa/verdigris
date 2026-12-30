use crate::logic;
use crate::terms;

/// 700.2.
///
/// A spell or ability is modal if it has two or more options in a bulleted list preceded
/// by instructions for a player to choose a number of those options, such as “Choose one —.” Each
/// of those options is a mode. Modal cards printed prior to the Khans of Tarkir™ set didn’t use
/// bulleted lists for the modes; these cards have received errata in the Oracle card reference so
/// the modes do appear in a bulleted list.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Modes {
    pub modes: Vec<logic::Effect>,
    /// How many modes are chosen, as printed on the card (700.2: “instructions for a player
    /// to choose a number of those options”). An ability may say it instead
    /// (`Modification::ModeCount`, written by a keyword such as spree, 702.172a); casting
    /// then reads the count from that ability. `choose_spree` / `choose_tiered` write no
    /// count here (`exactly(0)`) because their keywords say it.
    pub count: terms::ModeCount,
    /// The cost listed before each mode (700.2h: “Some modal spells have one or more modes with a
    /// cost listed before the effect of that mode”), parallel to `modes`: `mode_costs[i]` is paid
    /// when mode `i` is chosen. Empty for a modal spell with no per-mode costs.
    pub mode_costs: Vec<terms::ActionCost>,
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::Modes;

    #[test]
    fn test_usage() {
        let modes = Modes {
            modes: vec![card_text::draw(1), card_text::gain_life(1)],
            count: terms::ModeCount::one(),
            mode_costs: Vec::new(),
        };
        assert_eq!(modes.modes.len(), 2);
        assert_eq!(modes.mode_costs, Vec::<terms::ActionCost>::new());
        assert_eq!(
            modes.modes[0].kind,
            terms::EffectKind::Draw(terms::Amount::Fixed(1))
        );
        assert_eq!(
            logic::Effect::from_kind(terms::EffectKind::Modes(modes.clone())).kind,
            terms::EffectKind::Modes(modes)
        );
    }
}
