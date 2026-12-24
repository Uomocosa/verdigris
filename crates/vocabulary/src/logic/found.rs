use crate::terms;

/// The cards a search found (701.23a): the follow-up of a search names them, and a `put` moves
/// them. The search applies its follow-up once, with every card it found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Found;

#[rustfmt::skip]
impl Found {
    /// The found cards as a reference a following effect can name.
    #[must_use]
    pub const fn objects(self) -> terms::ArgRef { terms::ArgRef::Created }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    #[test]
    fn test_usage() {
        assert_eq!(logic::Found.objects(), terms::ArgRef::Created);
    }
}
