use crate::prelude::*;

/// 714.2b “{rN}—[Effect]” means “When one or more lore counters are put onto this Saga, if
/// the number of lore counters on it was less than N and became at least N, [effect].”
///
/// # See also
///
/// 122.6. Some spells and abilities refer to counters being put on an object. This refers to
/// putting counters on that object while it’s on the battlefield and also to an object that’s
/// given counters as it enters the battlefield.
#[definition("714.2b/enter-with-lore")]
pub fn enter_with_lore() -> Definition<events::MoveToZone> {
    put_into(BATTLEFIELD).with_subject(events::MoveToZone::NEW_OBJECT)
}
