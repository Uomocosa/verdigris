use crate::terms;

/// “As this object enters, <choice>” (614.12a): the choice is made before the object enters.
/// `then` (in `card_text`) adds the follow-up that reads the choice's result.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AsEntering {
    pub choice: terms::EnteringChoice,
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::AsEntering;

    #[test]
    fn test_usage() {
        let as_entering = AsEntering {
            choice: terms::EnteringChoice::Reveal(terms::AnyNumberOf {
                filter: logic::Filter::card(),
            }),
        };
        assert_eq!(
            as_entering.choice,
            terms::EnteringChoice::Reveal(terms::AnyNumberOf {
                filter: logic::Filter::card(),
            })
        );
    }
}
