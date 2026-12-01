use atomic_delegate_macros::atomic_delegates;
use vocabulary::rules::traits::event::Event;

use crate::rules;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub(crate) event: rules::EventId,
    pub(crate) arguments: Vec<rules::ArgValue>,
}

#[atomic_delegates]
impl Candidate {
    #[must_use]
    pub fn from_event<E: Event>(event: &E) -> Option<Self> {}
}

#[atomic_delegates]
impl Candidate {
    #[must_use]
    pub fn into_event<E: Event>(&self) -> Option<E> {}
    #[must_use]
    pub fn values(&self) -> Option<(frogmyr::Value, frogmyr::Value, frogmyr::Value)> {}
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::legality::Candidate;
    use crate::players;

    #[test]
    fn test_usage() {
        let card = bevy::prelude::Entity::PLACEHOLDER;
        let event = events::DeclareBlocker {
            blocker: card,
            attacker: card,
            player: players::PlayerId(card),
        };
        let candidate = Candidate::from_event(&event).unwrap();
        assert_eq!(candidate.into_event(), Some(event));
    }
}
