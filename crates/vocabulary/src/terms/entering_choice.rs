use crate::terms;

/// What a player chooses as the permanent enters (614.12a): the choice is made before it enters
/// and the number chosen is what the follow-up reads (`Amount::ChosenAsEntersCount`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EnteringChoice {
    /// 702.38a: reveal any number of cards matching the filter (amplify).
    Reveal(terms::AnyNumberOf),
    /// 702.82a/c: sacrifice any number of permanents matching the filter (devour).
    Sacrifice(terms::AnyNumberOf),
    /// 702.155b/714.3a: choose a number from one to the entering Saga's final chapter
    /// number (read ahead); the follow-up reads the number chosen. The upper bound is
    /// that final chapter number, read from the entering object's characteristics when
    /// the choice is asked (614.12a).
    ChooseNumber,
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
            EnteringChoice::Sacrifice(any.clone())
        );
        assert_ne!(EnteringChoice::ChooseNumber, EnteringChoice::Reveal(any));
    }
}
