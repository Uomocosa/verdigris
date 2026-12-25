use crate::terms;

/// What a player chooses as the permanent enters (614.12a): the choice is made before it enters
/// and the number chosen is what the follow-up reads (`Amount::ChosenAsEntersCount`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EnteringChoice {
    /// 702.38a: reveal any number of cards matching the filter (amplify).
    Reveal(terms::AnyNumberOf),
    /// 702.82a/c: sacrifice any number of permanents matching the filter (devour).
    Sacrifice(terms::AnyNumberOf),
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::EnteringChoice;

    #[test]
    fn test_usage() {
        let any = terms::AnyNumberOf {
            filter: logic::Filter::card(),
        };
        assert_eq!(
            EnteringChoice::Reveal(any.clone()),
            EnteringChoice::Reveal(any.clone())
        );
        assert_ne!(
            EnteringChoice::Reveal(any.clone()),
            EnteringChoice::Sacrifice(any)
        );
    }
}
