use crate::prelude::*;

/// 714.2b “{rN}—[Effect]” means “When one or more lore counters are put onto this Saga, if
/// the number of lore counters on it was less than N and became at least N, [effect].”
///
/// # See also
///
/// 122.6. Some spells and abilities refer to counters being put on an object. This refers to
/// putting counters on that object while it’s on the battlefield and also to an object that’s
/// given counters as it enters the battlefield.
pub const ENTER_WITH_LORE: logic::Definition<events::MoveToZone> =
    logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("714.2b/enter-with-lore");

fn default() -> logic::Definition {
    let new_object = terms::ArgRef::NewObjectIn {
        object: events::MoveToZone::OBJECT,
        zone: events::MoveToZone::TO,
    };
    let entering: logic::Definition<events::MoveToZone> =
        logic::Condition::EventIs(events::MoveToZone::ID, new_object).into();
    (entering & zone_is(BATTLEFIELD).of(events::MoveToZone::TO)).into()
}
