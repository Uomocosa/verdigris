use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

/// The event that makes a triggered ability trigger.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TriggerEvent {
    CastSpell(logic::Filter),
    Enters(logic::Filter),
    BeginningOfStep(logic::Step, logic::Players),
    BeginningOfNextCleanup,
    AttacksAndIsntBlocked,
    /// `subject.provided(definition)`: the subject meets the definition as one of the events
    /// the definition is about happens.
    Provided {
        subject: logic::Filter,
        definition: logic::Definition,
    },
    Blocks,
    BlocksACreatureWith(logic::Filter),
    BecomesBlocked,
    GainLife(logic::Players),
    DealsDamage {
        combat: bool,
        to: logic::Players,
    },
    Dies,
}

impl TriggerEvent {
    #[must_use]
    pub const fn beginning_of_next_cleanup() -> Self {
        Self::BeginningOfNextCleanup
    }
}

#[atomic_delegates]
impl TriggerEvent {
    #[must_use]
    pub const fn if_(self, condition: logic::Condition) -> terms::Trigger {}
}
