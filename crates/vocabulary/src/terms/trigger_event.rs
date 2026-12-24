use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

/// The event that makes a triggered ability trigger.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TriggerEvent {
    BeginningOfStep(logic::Step, logic::Players),
    /// The next time this step begins, for the given players; a delayed triggered ability fires
    /// once and is gone. (CR 603.7b)
    BeginningOfNext(logic::Step, logic::Players),
    /// `subject.provided(definition)`: the subject meets the definition as one of the events
    /// the definition is about happens.
    Provided {
        subject: logic::Filter,
        definition: logic::Definition,
    },
}

impl TriggerEvent {
    /// “the next cleanup step” names no player (Waylay, 603.7b): any player's cleanup step.
    #[must_use]
    pub const fn beginning_of_next_cleanup() -> Self {
        Self::BeginningOfNext(logic::Step::Cleanup, logic::Players::All)
    }

    /// 607.2b: a trigger whose event says “this way” joins the pair its replacement opened.
    #[must_use]
    pub fn joins_this_way(&self) -> bool {
        let Self::Provided { definition, .. } = self else {
            return false;
        };
        definition.has_this_way()
    }
}

#[atomic_delegates]
impl TriggerEvent {
    #[must_use]
    pub const fn if_(self, condition: logic::Condition) -> terms::Trigger {}
}
