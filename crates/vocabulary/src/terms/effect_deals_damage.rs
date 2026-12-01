use crate::logic;
use crate::terms;
use derive_more::{Deref, From};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref, From)]
pub struct DealsDamage(pub u32);

impl DealsDamage {
    #[must_use]
    pub fn to(self, target: impl Into<logic::Target>) -> logic::Effect {
        let kind = terms::EffectKind::Damage(*self);
        logic::Effect {
            kind,
            follow_ups: [None, None, None, None],
            target: Some(target.into()),
            affected: None,
            duration: terms::Duration::UntilEndOfTurn,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::terms;

    use crate::any_target;

    use super::DealsDamage;

    #[test]
    fn test_usage() {
        let effect = DealsDamage::from(3u32).to(card_text::target(1, any_target()));
        assert_eq!(effect.kind, terms::EffectKind::Damage(3));
        assert_eq!(effect.target, Some(card_text::target(1, any_target())));
    }
}
