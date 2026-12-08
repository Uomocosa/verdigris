use crate::prelude::*;

/// 702.63a
///
/// “Vanishing N” means “This permanent enters with N time counters on it,” “At the beginning of
/// your upkeep, if this permanent has a time counter on it, remove a time counter from it,” and
/// “When the last time counter is removed from this permanent, sacrifice it.”
///
/// # See also
///
/// 702.62a “When the last time counter is removed from this card, if it’s exiled, you may play it
/// without paying its mana cost if able. If you don’t, it remains exiled. If you cast a creature
/// spell this way, it gains haste until you lose control of the spell or the permanent it
/// becomes.”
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
