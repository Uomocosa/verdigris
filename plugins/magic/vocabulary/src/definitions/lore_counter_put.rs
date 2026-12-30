use crate::prelude::*;

/// 714.2b “{rN}—[Effect]” means “When one or more lore counters are put onto this Saga, if
/// the number of lore counters on it was less than N and became at least N, [effect].”
pub const LORE_COUNTER_PUT: logic::Definition<events::PutCounters> =
    logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("714.2b/lore-counter-put");

fn default() -> logic::Definition {
    let lore_counter_put: logic::Definition<events::PutCounters> =
        logic::Definition::event::<events::PutCounters>()
            & events::PutCounters::KIND.is_counter(LORE);
    lore_counter_put.into()
}
