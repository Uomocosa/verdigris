use crate::logic;
use crate::terms;

/// Builds the effect kind a quantity produces, and the builder that finishes it.
pub trait Gets {
    /// `Lasting` for a continuous change, `logic::Effect` for a one-shot change.
    type Output;

    #[must_use]
    fn kind(self) -> terms::EffectKind;

    /// Wrap the effect under construction in the builder this quantity needs.
    fn build(effect: logic::Effect) -> Self::Output;
}

#[cfg(test)]
mod tests {
    use crate::logic::Gets;
    use crate::terms;

    use crate::POISON;

    #[test]
    fn test_usage() {
        assert_eq!(
            (3 * POISON).kind(),
            terms::EffectKind::PutCounters {
                kind: POISON,
                amount: terms::Amount::Fixed(3),
            }
        );
    }
}
