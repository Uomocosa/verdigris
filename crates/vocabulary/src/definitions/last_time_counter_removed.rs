use crate::prelude::*;

/// 702.63a
///
/// “Vanishing N” means “This permanent enters with N time counters on it,” “At the beginning of
/// your upkeep, if this permanent has a time counter on it, remove a time counter from it,” and
/// “When the last time counter is removed from this permanent, sacrifice it.”
///
/// # See also
///
/// When the last time counter is removed from this card while it is exiled, its owner may play it
/// without paying its mana cost if able; if they don’t, it remains exiled. A creature spell cast
/// this way gains haste until its caster loses control of the spell or the permanent it becomes.
/// (CR 702.62a)
pub const LAST_TIME_COUNTER_REMOVED: logic::Definition<events::RemoveCounters> =
    logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("702.63a/last-time-counter-removed");

fn default() -> logic::Definition {
    let last_time_counter_removed: logic::Definition<events::RemoveCounters> =
        logic::Definition::event::<events::RemoveCounters>()
            & events::RemoveCounters::KIND.is_counter(TIME)
            & counters(TIME).of(events::RemoveCounters::RECIPIENT).is(exactly(0));
    last_time_counter_removed.into()
}
