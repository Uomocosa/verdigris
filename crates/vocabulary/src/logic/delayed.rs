use derive_more::Deref;

use crate::logic;

/// A delayed triggered ability creation (`delayed(..)`, 603.7).
///
/// An effect that creates the delayed trigger, kept distinct from an ordinary effect
/// so that `as_enters(..)` accepts it as the entering follow-up (dash, warp, blitz) and
/// refuses an ordinary effect such as `as_enters(draw(1))`.
#[derive(Debug, Clone, PartialEq, Eq, Deref)]
pub struct Delayed(#[deref] pub(crate) logic::Effect);

impl From<Delayed> for logic::Effect {
    fn from(delayed: Delayed) -> Self {
        let Delayed(effect) = delayed;
        effect
    }
}

impl std::ops::BitAnd<Delayed> for logic::Effect {
    type Output = Self;
    fn bitand(self, rhs: Delayed) -> Self {
        let Delayed(effect) = rhs;
        self & effect
    }
}

impl std::ops::BitAnd<logic::Effect> for Delayed {
    type Output = logic::Effect;
    fn bitand(self, rhs: logic::Effect) -> Self::Output {
        let Self(effect) = self;
        effect & rhs
    }
}

impl std::ops::BitAnd<Self> for Delayed {
    type Output = logic::Effect;
    fn bitand(self, rhs: Self) -> Self::Output {
        let Self(effect) = self;
        let Self(other) = rhs;
        effect & other
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::Delayed;

    #[test]
    fn test_usage() {
        let delayed = Delayed(logic::Effect::from_kind(terms::EffectKind::Nothing));
        let effect: logic::Effect = delayed.clone().into();
        assert_eq!(effect.kind, terms::EffectKind::Nothing);
        let joined = card_text::draw(1) & delayed;
        assert_eq!(joined.follow_ups[0], Some(terms::EffectKind::Nothing));
    }
}
