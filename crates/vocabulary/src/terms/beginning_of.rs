use crate::logic;
use crate::terms;
use derive_more::Deref;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct BeginningOf(pub logic::Step);

#[rustfmt::skip]
impl BeginningOf {
    #[must_use]
    pub fn of(self, players: impl Into<logic::Players>) -> terms::TriggerEvent {
        terms::TriggerEvent::BeginningOfStep(*self, players.into())
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;

    use crate::terms;

    use crate::card_text;

    use crate::UPKEEP;
    use crate::YOU;

    use super::BeginningOf;

    #[test]
    fn test_usage() {
        let beginning = BeginningOf(logic::Step::Upkeep);
        assert_eq!(*beginning, logic::Step::Upkeep);
        assert_eq!(
            card_text::beginning_of(UPKEEP).of(YOU),
            terms::TriggerEvent::BeginningOfStep(logic::Step::Upkeep, logic::Players::You)
        );
    }
}
