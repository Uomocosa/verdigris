use crate::terms;

/// The cards an effect revealed from the top of a library (701.20a), in library order.
///
/// The follow-up names the ones the player picked to cast (“you may cast any of those cards”,
/// 702.60a) and the revealed cards that were not cast, which are still in the library when the
/// follow-up that puts them on the bottom is applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Revealed;

#[rustfmt::skip]
impl Revealed {
    /// The revealed cards the player picked (“any of those cards” the player casts).
    #[must_use]
    pub const fn chosen(self) -> terms::ArgRef { terms::ArgRef::RevealedChosen }

    /// The revealed cards that were not cast, in the order they were revealed.
    #[must_use]
    pub const fn not_cast(self) -> terms::ArgRef { terms::ArgRef::RevealedNotCast }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    #[test]
    fn test_usage() {
        assert_eq!(logic::Revealed.chosen(), terms::ArgRef::RevealedChosen);
        assert_eq!(logic::Revealed.not_cast(), terms::ArgRef::RevealedNotCast);
    }
}
