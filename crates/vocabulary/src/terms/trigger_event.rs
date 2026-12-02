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
    Attacks,
    AttacksAlone,
    AttacksAndIsntBlocked,
    CreatureAttacks(logic::Filter),
    Blocks,
    BlocksACreatureWith(logic::Filter),
    BecomesBlocked,
    GainLife(logic::Players),
    DealsDamage { combat: bool, to: logic::Players },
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

    /// Trigger only if the condition holds when the event happens (CR 603.2); unlike `if_`,
    /// it is not checked again as the ability resolves.
    #[must_use]
    pub const fn provided(self, condition: logic::Condition) -> terms::Trigger {}
}
