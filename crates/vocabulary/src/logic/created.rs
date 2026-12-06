use crate::terms;

/// The result of an effect that created objects: the objects it put onto the battlefield.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Created;

#[rustfmt::skip]
impl Created {
    /// The created objects as a reference a following effect can name.
    #[must_use]
    pub const fn tokens(&self) -> terms::ArgRef { terms::ArgRef::Created }

    /// The object the effect put onto the battlefield (400.7j).
    #[must_use]
    pub const fn new_object(&self) -> terms::ArgRef { terms::ArgRef::Created }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    #[test]
    fn test_usage() {
        assert_eq!(logic::Created.tokens(), terms::ArgRef::Created);
    }
}
