use crate::terms;

/// The cards an effect looked at (701.20e): the top N cards of a library. The follow-up of a look
/// names the one card the player picks from them, and the rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Looked;

#[rustfmt::skip]
impl Looked {
    /// The card the player picked from the looked-at cards (“one of them”).
    #[must_use]
    pub const fn one(self) -> terms::ArgRef { terms::ArgRef::LookedOne }

    /// The looked-at cards the player did not pick (“the rest”).
    #[must_use]
    pub const fn rest(self) -> terms::ArgRef { terms::ArgRef::LookedRest }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    #[test]
    fn test_usage() {
        assert_eq!(logic::Looked.one(), terms::ArgRef::LookedOne);
        assert_eq!(logic::Looked.rest(), terms::ArgRef::LookedRest);
    }
}
