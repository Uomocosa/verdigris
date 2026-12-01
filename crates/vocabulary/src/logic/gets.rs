use crate::terms;

/// Builds the effect kind a quantity produces.
pub trait Gets {
    #[must_use]
    fn kind(self) -> terms::EffectKind;
}

#[cfg(test)]
mod tests {
    use crate::logic::Gets;
    use crate::terms;

    use crate::POISON;

    #[test]
    fn test_usage() {
        assert_eq!((3 * POISON).kind(), terms::EffectKind::Poison(3 * POISON));
    }
}
