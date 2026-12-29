use crate::terms;

/// The result of an effect that made a player lose life: the life lost this way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct LifeLost;

#[rustfmt::skip]
impl LifeLost {
    /// 702.101a: “the total life lost this way” by the effect this follows, for a follow-up
    /// that gains that much life itself.
    #[must_use]
    pub const fn total(&self) -> terms::Amount { terms::Amount::LifeLostByPreviousEffect }
}

#[cfg(test)]
mod tests {
    use crate::YOU;
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    #[test]
    fn test_usage() {
        assert_eq!(
            logic::LifeLost.total(),
            terms::Amount::LifeLostByPreviousEffect
        );
        let chained = YOU.lose_life(2).then(|lost| card_text::gain_life(lost.total()));
        assert_eq!(
            chained.kind,
            terms::EffectKind::LoseLife(terms::Amount::Fixed(2))
        );
        assert_eq!(
            chained.then.as_deref().map(|effect| &effect.kind),
            Some(&terms::EffectKind::GainLife(
                terms::Amount::LifeLostByPreviousEffect
            )),
            "702.101a: the follow-up gains the total life lost this way"
        );
    }
}
