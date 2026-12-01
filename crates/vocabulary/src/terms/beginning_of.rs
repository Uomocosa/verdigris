use crate::logic;
use crate::terms;
use derive_more::Deref;

use crate::rules;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct BeginningOf(pub logic::Step);

#[rustfmt::skip]
impl BeginningOf {
    #[must_use]
    pub fn of(self, players: impl Into<rules::Players>) -> terms::TriggerEvent {
        terms::TriggerEvent::BeginningOfStep(*self, players.into())
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::card_text;
    use crate::logic;

    use crate::UPKEEP;
    use crate::YOU;
    use crate::rules;

    use super::BeginningOf;

    #[test]
    fn test_usage() {
        let beginning = BeginningOf(logic::Step::Upkeep);
        assert_eq!(*beginning, logic::Step::Upkeep);
        assert_eq!(
            card_text::beginning_of(UPKEEP).of(YOU),
            terms::TriggerEvent::BeginningOfStep(logic::Step::Upkeep, rules::Players::You)
        );
    }
}
