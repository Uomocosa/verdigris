use crate::terms;

/// The objects a player chose while an effect resolved (608.2d).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Chosen;

#[rustfmt::skip]
impl Chosen {
    /// One chosen object, as the follow-up effect's object.
    #[must_use]
    pub const fn object(self) -> terms::ArgRef {
        terms::ArgRef::Chosen
    }

    /// Every chosen object.
    #[must_use]
    pub const fn objects(self) -> terms::ArgRef {
        terms::ArgRef::Chosen
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::Chosen;

    #[test]
    fn test_usage() {
        let chosen = Chosen;
        assert_eq!(chosen.object(), terms::ArgRef::Chosen);
        assert_eq!(chosen.objects(), terms::ArgRef::Chosen);
        assert_eq!(logic::Chosen, chosen);
    }
}
