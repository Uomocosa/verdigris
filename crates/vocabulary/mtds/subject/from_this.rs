use crate::events;
use crate::terms;

pub const fn from_this(_: terms::This) -> terms::Subject {
    terms::Subject::One(terms::ArgRef::SourceOf(
        events::AbilityContext::SPELL_OR_ABILITY,
    ))
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::events;

    use super::from_this;

    #[test]
    fn test_usage() {
        assert_eq!(
            from_this(terms::This),
            terms::Subject::One(terms::ArgRef::SourceOf(
                events::AbilityContext::SPELL_OR_ABILITY,
            ))
        );
    }
}
