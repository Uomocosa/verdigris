use crate::terms;

/// The cards an effect exiled from the top of a library (701.13a), in the order exiled.
///
/// The follow-up names the last one exiled (“that card”, 702.85a) and the ones that were not
/// cast, which are still in exile when the follow-up that puts them on the bottom is applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExiledFromTop;

#[rustfmt::skip]
impl ExiledFromTop {
    /// The last card exiled (“that card”): the one matching the stop condition, when one turned up.
    #[must_use]
    pub const fn last(self) -> terms::ArgRef { terms::ArgRef::ExiledLast }

    /// The exiled cards that were not cast, in the order they were exiled.
    #[must_use]
    pub const fn not_cast(self) -> terms::ArgRef { terms::ArgRef::ExiledNotCast }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    #[test]
    fn test_usage() {
        assert_eq!(logic::ExiledFromTop.last(), terms::ArgRef::ExiledLast);
        assert_eq!(
            logic::ExiledFromTop.not_cast(),
            terms::ArgRef::ExiledNotCast
        );
    }
}
