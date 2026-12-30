use crate::prelude::*;

/// 702.72c
///
/// A permanent is “championed” by another permanent if the latter exiles the former as the
/// direct result of a champion ability.
///
/// # Notes
///
/// “As the direct result of a champion ability” is `by_ability(CHAMPION)`: a resolving
/// champion ability writes its keyword id as the exile move's `cause` (608.2), so a third
/// permanent watching another permanent’s champion exile triggers too, and a linked exile by
/// another ability does not.
pub const CHAMPIONED: logic::Definition<events::MoveToZone> = logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("702.72c/championed");

fn default() -> logic::Definition {
    (put_into(EXILE) & by_ability(CHAMPION)).into()
}
