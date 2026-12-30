use crate::logic;
use crate::terms;

/// What a player chooses as the permanent enters (614.12a): the choice is made before it
/// enters and the number chosen is what the follow-up reads (`Amount::ChosenAsEntersCount`).
///
/// A choose-an-opponent choice is two choices before it enters: the opponent, then that
/// player may put the follow-up's counters on it (the count is then 1, or 0 if they decline).
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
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
    /// 702.104a: “choose an opponent. That player may put an additional N +1/+1 counters
    /// on it as it enters” (tribute). The controller chooses one opponent; that player
    /// then decides with the shared `MAY` pick whether the counters go on it, so the
    /// number the follow-up reads is 1 if they put them on it and 0 if they decline.
    ChooseOpponent,
}

impl From<terms::EnteringSacrifice> for EnteringChoice {
    fn from(sacrifice: terms::EnteringSacrifice) -> Self {
        Self::Sacrifice(sacrifice.cards)
    }
}

/// `reveal(any_number_of(..))` reads as an entering choice (702.38a amplify);
/// `sacrifice(any_number_of(..))` reads as one through its
/// `EnteringSacrifice` (702.82a/c devour, above). A reveal naming one
/// object (`reveal(THIS)`) read this way names every card.
impl From<logic::CostOrEffect> for EnteringChoice {
    fn from(choice: logic::CostOrEffect) -> Self {
        choice.entering_reveal.map_or_else(
            || {
                Self::Reveal(terms::AnyNumberOf {
                    filter: logic::Filter::from_condition(logic::Condition::True),
                })
            },
            Self::Reveal,
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::YOU;
    use crate::card_text;
    use crate::card_text::{any_number_of, creature, sacrifice};
    use crate::terms;

    use super::EnteringChoice;

    #[test]
    fn test_usage() {
        let any = terms::AnyNumberOf {
            filter: card_text::card(),
        };
        assert_eq!(
            EnteringChoice::Reveal(any.clone()),
            EnteringChoice::Reveal(any.clone())
        );
        assert_ne!(
            EnteringChoice::Reveal(any.clone()),
            EnteringChoice::Sacrifice(any.clone())
        );
        assert_ne!(
            EnteringChoice::ChooseNumber,
            EnteringChoice::Reveal(any.clone())
        );
        assert_ne!(EnteringChoice::ChooseOpponent, EnteringChoice::ChooseNumber);
        assert_ne!(
            EnteringChoice::ChooseOpponent,
            EnteringChoice::Reveal(any.clone())
        );
        let devour: EnteringChoice = YOU.may(sacrifice(any_number_of(creature()))).into();
        assert_eq!(
            devour,
            EnteringChoice::Sacrifice(terms::AnyNumberOf { filter: creature() })
        );
        assert_ne!(devour, EnteringChoice::Reveal(any));
    }
}
