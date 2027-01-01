use crate::prelude::*;

/// 714.2b “{rN}—[Effect]” means “When one or more lore counters are put onto this Saga, if
/// the number of lore counters on it was less than N and became at least N, [effect].”
#[definition("714.2b/lore-counter-put")]
pub fn lore_counter_put() -> Definition<events::PutCounters> {
    events::PutCounters::happens() & events::PutCounters::KIND.is_counter(LORE)
}
