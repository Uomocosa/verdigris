use crate::prelude::*;

/// 702.55a
///
/// Haunt is a triggered ability. “Haunt” on a permanent means “When this permanent is put
/// into a graveyard from the battlefield, exile it haunting target creature.” “Haunt” on an
/// instant or sorcery spell means “When this spell is put into a graveyard during its
/// resolution, exile it haunting target creature.”
pub const PUT_INTO_GRAVEYARD_DURING_RESOLUTION: logic::Definition<events::MoveToZone> =
    logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("702.55a/put-into-graveyard-during-resolution");

fn default() -> logic::Definition {
    (PUT_INTO_GRAVEYARD
        & zone_is(STACK).of(events::MoveToZone::FROM)
        & logic::Condition::CausedBy(RESOLUTION_CAUSE))
    .into()
}
