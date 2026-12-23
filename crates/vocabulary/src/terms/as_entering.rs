use crate::terms;

/// “As this object enters, <reveal>” (614.12a): the choice is made before the object enters.
/// `then` (in `card_text`) adds the follow-up that reads the choice's result.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AsEntering {
    pub reveal: terms::Reveal,
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::AsEntering;

    #[test]
    fn test_usage() {
        let as_entering = AsEntering {
            reveal: terms::Reveal {
                cards: terms::AnyNumberOf {
                    filter: logic::Filter::card(),
                },
            },
        };
        assert_eq!(as_entering.reveal.cards.filter, logic::Filter::card());
    }
}
