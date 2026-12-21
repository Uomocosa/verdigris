use crate::logic;
use crate::terms;

/// 700.2.
///
/// A spell or ability is modal if it has two or more options in a bulleted list preceded
/// by instructions for a player to choose a number of those options, such as “Choose one —.” Each
/// of those options is a mode. Modal cards printed prior to the Khans of Tarkir™ set didn’t use
/// bulleted lists for the modes; these cards have received errata in the Oracle card reference so
/// the modes do appear in a bulleted list.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Modes {
    pub modes: Vec<logic::Effect>,
    pub count: terms::ModeCount,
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
        };
        assert_eq!(modes.modes.len(), 2);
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
