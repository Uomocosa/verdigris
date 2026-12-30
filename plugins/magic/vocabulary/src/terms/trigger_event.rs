use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

/// The event that makes a triggered ability trigger.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum TriggerEvent {
    BeginningOfStep(logic::Step, logic::Players),
    /// The next time this step begins, for the given players; a delayed triggered ability fires
    /// once and is gone. (CR 603.7b)
    BeginningOfNext(logic::Step, logic::Players),
    /// `subject.provided(definition)`: the subject meets the definition as one of the events
    /// the definition is about happens.
    Provided {
        subject: logic::Filter,
        definition: logic::Condition,
    },
    /// 603.12. A resolving spell or ability may allow or instruct a player to take an action
    /// and create a triggered ability that triggers “when [a player] [does or doesn’t]” take
    /// that action or “when [something happens] this way.” These reflexive triggered abilities
    /// follow the rules for delayed triggered abilities (see rule 603.7), except that they’re
    /// checked immediately after being created and trigger based on whether the trigger event
    /// or events occurred earlier during the resolution of the spell or ability that created
    /// them.
    ///
    /// A reflexive triggered ability created by `when_you_do` (“when you do”). The event
    /// already happened before this ability was created, so there is no future event to wait
    /// for: `r603_7` queues it on the stack as soon as it is created.
    Immediately,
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
